//! Settling one conflict: the user keeps their file or the server's; the other version stays
//! beside it as a conflict copy on this machine (never synced).

use jiff::Zoned;
use klappe_abgleich::{
    conflict_name, plan, Action, ConflictKind as Kind, Outcome, Seen, Stamp, Step,
};
use klappe_remote::Condition;
use klappe_store::{read_sync_file, remove_sync_file, sync_hash, write_sync_file};

use crate::abgleich::job::{seen_of, Job};
use crate::abgleich::problem::SyncProblem;
use crate::abgleich::server::join;
use crate::abgleich::Abgleich;
use crate::error::ServiceError;

/// Which version of a conflicting file stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// The file of this machine.
    Mine,
    /// The file on the server.
    Theirs,
}

impl Abgleich {
    /// Settles the conflict at `path` (as `Konflikt::path` has it) by `keep`. Fails if the file
    /// is no conflict any more, or was changed on the server meanwhile.
    pub fn resolve(&self, path: &str, keep: Keep) -> Result<(), ServiceError> {
        let ctx = self.context()?;
        let planned = plan(&ctx.local, &ctx.remote, &ctx.state, &ctx.ziel, &[]);
        let steps = match planned.refused {
            Some(_) => planned.held,
            None => planned.steps,
        };
        let step = steps.into_iter().find(|s| s.path == path);
        let Some(step) = step else {
            return Err(SyncProblem::NoConflict(path.to_string()).into());
        };
        let kind = match step.action {
            Action::Conflict(Kind::CaseClash) => {
                return Err(SyncProblem::CaseClash(path.to_string()).into())
            }
            Action::Conflict(kind) => kind,
            _ => return Err(SyncProblem::NoConflict(path.to_string()).into()),
        };

        let mut job = Job::new(self, ctx);
        let outcome = job.settle(&step, kind, keep)?;
        let Some(outcome) = outcome else {
            return Ok(());
        };

        job.record(&[(step.path, outcome)])
    }
}

impl Job<'_> {
    /// The new state of the path; `None` if the server gave no ETag for what was sent (the
    /// next run finds the same content on both sides and settles it).
    fn settle(
        &mut self,
        step: &Step,
        kind: Kind,
        keep: Keep,
    ) -> Result<Option<Outcome>, ServiceError> {
        match kind {
            Kind::BothChanged | Kind::BothAdded => self.settle_both(step, keep),
            Kind::ChangedHereDeletedThere => self.settle_gone_there(step, keep),
            _ => self.settle_gone_here(step, keep),
        }
    }

    /// Both sides hold the file: the one not kept goes aside as a copy.
    fn settle_both(&mut self, step: &Step, keep: Keep) -> Result<Option<Outcome>, ServiceError> {
        match keep {
            Keep::Mine => {
                let theirs = self.theirs(step)?;
                self.aside(step, &theirs)?;
                let condition = self.upload_condition(step);
                self.send(step, condition)
            }
            Keep::Theirs => {
                let mine = self.mine(step)?;
                self.aside(step, &mine)?;
                self.take(step).map(Some)
            }
        }
    }

    /// Changed here, deleted on the server: mine goes up again, or goes aside and away.
    fn settle_gone_there(
        &mut self,
        step: &Step,
        keep: Keep,
    ) -> Result<Option<Outcome>, ServiceError> {
        match keep {
            Keep::Mine => self.send(step, Condition::IfNew),
            Keep::Theirs => {
                let mine = self.mine(step)?;
                self.aside(step, &mine)?;
                remove_sync_file(&self.ab.dir, step.local_path())?;

                Ok(Some(Outcome::Gone))
            }
        }
    }

    /// Deleted here, changed on the server: the server's file comes down, or goes aside and is
    /// deleted there.
    fn settle_gone_here(
        &mut self,
        step: &Step,
        keep: Keep,
    ) -> Result<Option<Outcome>, ServiceError> {
        match keep {
            Keep::Mine => {
                let theirs = self.theirs(step)?;
                self.aside(step, &theirs)?;
                let remote = self.remote_of(step)?;
                let etag = Some(remote.etag.as_str()).filter(|e| !e.is_empty());
                self.ab
                    .client
                    .delete(&join(&self.path, &remote.path), etag)?;

                Ok(Some(Outcome::Gone))
            }
            Keep::Theirs => self.take(step).map(Some),
        }
    }

    fn remote_of(&self, step: &Step) -> Result<klappe_abgleich::Remote, ServiceError> {
        step.there
            .as_deref()
            .and_then(|t| self.remote.get(t))
            .cloned()
            .ok_or_else(|| SyncProblem::NoConflict(step.path.clone()).into())
    }

    fn mine(&self, step: &Step) -> Result<Vec<u8>, ServiceError> {
        read_sync_file(&self.ab.dir, step.local_path())?
            .ok_or_else(|| SyncProblem::NoConflict(step.path.clone()).into())
    }

    fn theirs(&self, step: &Step) -> Result<Vec<u8>, ServiceError> {
        let remote = self.remote_of(step)?;

        self.ab
            .client
            .get(&join(&self.path, &remote.path))?
            .ok_or_else(|| SyncProblem::NoConflict(step.path.clone()).into())
    }

    /// Lays `bytes` beside the file as its conflict copy, in local time.
    fn aside(&self, step: &Step, bytes: &[u8]) -> Result<(), ServiceError> {
        let name = conflict_name(step.local_path(), stamp());

        Ok(write_sync_file(&self.ab.dir, &name, bytes)?)
    }

    /// Sends the local file under `condition`; a changed server file is an error.
    fn send(&mut self, step: &Step, condition: Condition) -> Result<Option<Outcome>, ServiceError> {
        let bytes = self.mine(step)?;
        let etag = self.put(step.remote_path(), &bytes, condition)?;
        let mut seen = Seen {
            hash: sync_hash(&bytes),
            etag: etag.unwrap_or_default(),
            size: bytes.len() as u64,
            modified: String::new(),
        };
        if let Some(listed) = self.listed(step.remote_path())? {
            seen.size = listed.size;
            seen.modified = listed.modified;
            if seen.etag.is_empty() {
                seen.etag = listed.etag;
            }
        }
        if seen.etag.is_empty() {
            return Ok(None);
        }

        Ok(Some(Outcome::Synced(seen)))
    }

    /// Writes the server's file here.
    fn take(&mut self, step: &Step) -> Result<Outcome, ServiceError> {
        let bytes = self.theirs(step)?;
        write_sync_file(&self.ab.dir, step.local_path(), &bytes)?;
        let remote = self.remote_of(step)?;

        Ok(Outcome::Synced(seen_of(&bytes, &remote)))
    }
}

fn stamp() -> Stamp {
    let now = Zoned::now();

    Stamp {
        year: now.year() as u16,
        month: now.month() as u8,
        day: now.day() as u8,
        hour: now.hour() as u8,
        minute: now.minute() as u8,
        second: now.second() as u8,
    }
}
