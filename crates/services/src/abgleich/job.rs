//! One run's work: each step of a plan applied on its own, then the state recorded.

use std::collections::{BTreeMap, BTreeSet};

use klappe_abgleich::{
    next_state, Action, ConflictKind as Kind, Local, Outcome, Remote, Seen, State, Step,
};
use klappe_remote::{join, Condition};
use klappe_store::{read_sync_file, remove_sync_file, sync_hash, write_state, write_sync_file};

use crate::abgleich::lauf::{kind_of, Konflikt, Lauf, Moved};
use crate::abgleich::problem::{is_changed, is_fatal};
use crate::abgleich::server::{find_file, list_tree};
use crate::abgleich::{Abgleich, Context};
use crate::error::ServiceError;

/// What applying one step came to.
pub(super) enum Done {
    /// Both sides hold this now.
    Synced(Moved, Seen),
    /// The path is gone on both sides.
    Gone(Moved),
    Conflict(Kind),
    /// Not applied: the file changed meanwhile, or it is not as planned. The next run decides.
    Skipped,
}

pub(super) struct Job<'a> {
    pub(super) ab: &'a Abgleich,
    pub(super) path: String,
    pub(super) ziel: String,
    pub(super) state: State,
    pub(super) local: BTreeMap<String, Local>,
    pub(super) remote: BTreeMap<String, Remote>,
    /// Server folders known to be there, so a run asks for each once.
    made: BTreeSet<String>,
    /// Names the server listed but Klappe left out: while there are any, a file missing on
    /// the server may be one renamed there, so nothing is deleted here.
    left_out: Vec<String>,
}

impl<'a> Job<'a> {
    pub(super) fn new(ab: &'a Abgleich, ctx: Context) -> Self {
        Job {
            ab,
            path: ctx.path,
            ziel: ctx.ziel,
            state: ctx.state,
            local: ctx.local.into_iter().map(|f| (f.path.clone(), f)).collect(),
            remote: ctx
                .remote
                .into_iter()
                .map(|f| (f.path.clone(), f))
                .collect(),
            made: BTreeSet::new(),
            left_out: ctx.left_out,
        }
    }

    /// Applies `steps` one by one and records the state. A failed step is left for the next
    /// run; one that would fail every step (no network, login refused) ends the run, after the
    /// state of what was done is recorded.
    pub(super) fn apply(mut self, steps: &[Step]) -> Result<Lauf, ServiceError> {
        let mut lauf = Lauf {
            left_out: self.left_out.clone(),
            ..Lauf::default()
        };
        let mut applied: Vec<(String, Outcome)> = Vec::new();
        let mut unsure: Vec<(String, String, Seen)> = Vec::new();
        let mut fatal = None;

        for step in steps {
            let done = match self.step(step) {
                Ok(done) => done,
                Err(e) if is_fatal(&e) => {
                    fatal = Some(e);
                    break;
                }
                Err(_) => Done::Skipped,
            };
            match done {
                Done::Synced(Moved::Up, seen) if seen.etag.is_empty() => {
                    lauf.count(Moved::Up);
                    unsure.push((step.path.clone(), step.remote_path().to_string(), seen));
                }
                Done::Synced(moved, seen) => {
                    lauf.count(moved);
                    applied.push((step.path.clone(), Outcome::Synced(seen)));
                }
                Done::Gone(moved) => {
                    lauf.count(moved);
                    applied.push((step.path.clone(), Outcome::Gone));
                }
                Done::Conflict(kind) => lauf.conflicts.push(Konflikt {
                    path: step.path.clone(),
                    kind: kind_of(kind),
                }),
                Done::Skipped => lauf.skipped.push(step.path.clone()),
            }
        }

        applied.extend(self.listed_uploads(unsure, &mut lauf));
        self.record(&applied)?;

        match fatal {
            Some(e) => Err(e),
            None => Ok(lauf),
        }
    }

    /// Writes the state with `applied` taken in.
    pub(super) fn record(&self, applied: &[(String, Outcome)]) -> Result<(), ServiceError> {
        let next = next_state(&self.state, &self.ziel, applied);

        Ok(write_state(&self.ab.state_file, &next.write()?)?)
    }

    /// The server did not return an ETag for these uploads: lists the folder once for the ETag
    /// and date. An upload still without an ETag is not recorded; it stays as it was.
    fn listed_uploads(
        &self,
        unsure: Vec<(String, String, Seen)>,
        lauf: &mut Lauf,
    ) -> Vec<(String, Outcome)> {
        if unsure.is_empty() {
            return Vec::new();
        }
        let listed = list_tree(&self.ab.client, &self.path).ok().flatten();
        let listed = listed.map(|tree| tree.files).unwrap_or_default();
        let find = |path: &str| listed.iter().find(|r| r.path == path);

        let mut out = Vec::new();
        for (key, remote_path, mut seen) in unsure {
            let Some(found) = find(&remote_path).filter(|r| !r.etag.is_empty()) else {
                lauf.skipped.push(key);
                continue;
            };
            seen.etag = found.etag.clone();
            seen.size = found.size;
            seen.modified = found.modified.clone();
            out.push((key, Outcome::Synced(seen)));
        }

        out
    }

    fn step(&mut self, step: &Step) -> Result<Done, ServiceError> {
        match step.action {
            Action::Upload => self.upload(step),
            Action::Download => self.download(step),
            Action::DeleteLocal => self.delete_here(step),
            Action::DeleteRemote => self.delete_there(step),
            Action::Conflict(kind @ (Kind::BothChanged | Kind::BothAdded)) => self.both(step, kind),
            Action::Conflict(kind) => Ok(Done::Conflict(kind)),
            Action::Same => self.same(step),
            Action::Forget => Ok(Done::Gone(Moved::Nothing)),
        }
    }

    fn upload(&mut self, step: &Step) -> Result<Done, ServiceError> {
        let Some(bytes) = self.read_planned(step)? else {
            return Ok(Done::Skipped);
        };
        let condition = self.upload_condition(step);

        match self.put(step.remote_path(), &bytes, condition) {
            Ok(etag) => {
                let seen = Seen {
                    hash: sync_hash(&bytes),
                    etag: etag.unwrap_or_default(),
                    size: bytes.len() as u64,
                    modified: String::new(),
                };
                Ok(Done::Synced(Moved::Up, seen))
            }
            Err(e) if is_changed(&e) => Ok(Done::Skipped),
            Err(e) => Err(e),
        }
    }

    /// The local bytes of the step's file, if they are still those the plan saw.
    fn read_planned(&self, step: &Step) -> Result<Option<Vec<u8>>, ServiceError> {
        let Some(here) = step.here.as_deref() else {
            return Ok(None);
        };
        let Some(bytes) = read_sync_file(&self.ab.dir, here)? else {
            return Ok(None);
        };
        let planned = self.local.get(here).map(|f| f.hash.as_str());

        Ok((planned == Some(sync_hash(&bytes).as_str())).then_some(bytes))
    }

    /// The server's file must still be the one listed; a new file must not exist yet.
    pub(super) fn upload_condition(&self, step: &Step) -> Condition {
        match step.there.as_deref().and_then(|t| self.remote.get(t)) {
            Some(r) if !r.etag.is_empty() => Condition::IfMatch(r.etag.clone()),
            Some(_) => Condition::Any,
            None => Condition::IfNew,
        }
    }

    fn download(&mut self, step: &Step) -> Result<Done, ServiceError> {
        let Some(remote) = step.there.as_deref().and_then(|t| self.remote.get(t)) else {
            return Ok(Done::Skipped);
        };
        let target = step.local_path();
        let current = read_sync_file(&self.ab.dir, target)?;
        let untouched = match (&step.here, &current) {
            (Some(here), Some(bytes)) => {
                self.local.get(here).map(|f| f.hash.as_str()) == Some(sync_hash(bytes).as_str())
            }
            (None, None) => true,
            _ => false,
        };
        if !untouched {
            return Ok(Done::Skipped);
        }

        let Some(bytes) = self.ab.client.get(&join(&self.path, &remote.path))? else {
            return Ok(Done::Skipped);
        };
        write_sync_file(&self.ab.dir, target, &bytes)?;

        Ok(Done::Synced(Moved::Down, seen_of(&bytes, remote)))
    }

    fn delete_here(&self, step: &Step) -> Result<Done, ServiceError> {
        let Some(here) = step.here.as_deref() else {
            return Ok(Done::Skipped);
        };
        if !self.left_out.is_empty() {
            return Ok(Done::Skipped);
        }
        let Some(bytes) = read_sync_file(&self.ab.dir, here)? else {
            return Ok(Done::Gone(Moved::Nothing));
        };
        let planned = self.local.get(here).map(|f| f.hash.as_str());
        if planned != Some(sync_hash(&bytes).as_str()) {
            return Ok(Done::Skipped);
        }
        remove_sync_file(&self.ab.dir, here)?;

        Ok(Done::Gone(Moved::Deleted))
    }

    fn delete_there(&self, step: &Step) -> Result<Done, ServiceError> {
        let Some(remote) = step.there.as_deref().and_then(|t| self.remote.get(t)) else {
            return Ok(Done::Skipped);
        };
        let etag = Some(remote.etag.as_str()).filter(|e| !e.is_empty());

        match self.ab.client.delete(&join(&self.path, &remote.path), etag) {
            Ok(()) => Ok(Done::Gone(Moved::Deleted)),
            Err(klappe_remote::RemoteError::Changed { .. }) => Ok(Done::Skipped),
            Err(e) => Err(e.into()),
        }
    }

    /// Both sides changed: the same content on both is no conflict.
    fn both(&self, step: &Step, kind: Kind) -> Result<Done, ServiceError> {
        let Some(remote) = step.there.as_deref().and_then(|t| self.remote.get(t)) else {
            return Ok(Done::Skipped);
        };
        let Some(mine) = read_sync_file(&self.ab.dir, step.local_path())? else {
            return Ok(Done::Skipped);
        };
        let Some(theirs) = self.ab.client.get(&join(&self.path, &remote.path))? else {
            return Ok(Done::Skipped);
        };
        if sync_hash(&mine) != sync_hash(&theirs) {
            return Ok(Done::Conflict(kind));
        }

        Ok(Done::Synced(Moved::Nothing, seen_of(&mine, remote)))
    }

    /// Unchanged on both sides: only the state takes in the current ETag and date.
    fn same(&self, step: &Step) -> Result<Done, ServiceError> {
        let here = step.here.as_deref().and_then(|h| self.local.get(h));
        let there = step.there.as_deref().and_then(|t| self.remote.get(t));
        let (Some(here), Some(there)) = (here, there) else {
            return Ok(Done::Skipped);
        };
        let seen = Seen {
            hash: here.hash.clone(),
            etag: there.etag.clone(),
            size: there.size,
            modified: there.modified.clone(),
        };

        Ok(Done::Synced(Moved::Nothing, seen))
    }

    /// Writes server file `rel`, its folder made first (once per run).
    pub(super) fn put(
        &mut self,
        rel: &str,
        bytes: &[u8],
        condition: Condition,
    ) -> Result<Option<String>, ServiceError> {
        let target = join(&self.path, rel);
        if let Some((parent, _)) = target.rsplit_once('/') {
            if !self.made.contains(parent) {
                self.ab.client.make_folder(parent)?;
                self.made.insert(parent.to_string());
            }
        }

        Ok(self.ab.client.put(&target, bytes, condition)?)
    }

    /// The listing of server file `rel` now.
    pub(super) fn listed(&self, rel: &str) -> Result<Option<Remote>, ServiceError> {
        let found = find_file(&self.ab.client, &join(&self.path, rel))?;

        Ok(found.map(|r| Remote {
            path: rel.to_string(),
            ..r
        }))
    }
}

/// What both sides hold after `bytes` went to or came from the server file `remote` lists.
pub(super) fn seen_of(bytes: &[u8], remote: &Remote) -> Seen {
    Seen {
        hash: sync_hash(bytes),
        etag: remote.etag.clone(),
        size: remote.size,
        modified: remote.modified.clone(),
    }
}
