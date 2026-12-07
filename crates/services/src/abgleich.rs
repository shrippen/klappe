//! The WebDAV sync of a project (D-73): the one interface the window calls, in a thread of its
//! own.
//!
//! ```text
//! window ──▶ Abgleich ──▶ store    the project's files, the state, the account (no password)
//!                    ├──▶ remote   the server: list, get, put and delete under a condition
//!                    └──▶ abgleich plan(): what goes up, comes down, is deleted or clashes
//! run: list both sides ─▶ plan ─▶ apply each step on its own ─▶ record the state
//! ```
//! A step applies only if the file is still what the plan saw (its hash here, its ETag there);
//! if not, it waits for the next run. The password is held in memory by the client alone.

mod job;
mod konto;
mod lauf;
mod problem;
mod resolve;
mod server;

use std::path::{Path, PathBuf};

use klappe_abgleich::{plan, Local, Remote, State};
use klappe_remote::{Account, Client, Trust};
use klappe_store::{read_state, remove_state, state_file, sync_files, write_state};

pub use konto::{read_konto, remove_konto, write_konto, Konto, NextcloudLogin};
pub use lauf::{ConflictKind, Held, HeldReason, HeldStep, Konflikt, Lauf, SyncAction, SyncSide};
pub use problem::SyncProblem;
pub use resolve::Keep;

use crate::error::ServiceError;
use job::Job;
use server::list_tree;

const PATH_SEPARATOR: char = '/';

/// Everything a run or a resolve works from: both sides listed, and the state.
struct Context {
    /// The server folder, below the account's address.
    path: String,
    /// The same as an address, which the state is made for.
    ziel: String,
    state: State,
    local: Vec<Local>,
    remote: Vec<Remote>,
    /// Names the server listed but Klappe leaves out (`server::Tree::left_out`).
    left_out: Vec<String>,
}

/// The connection of one project with its server folder.
#[derive(Debug)]
pub struct Abgleich {
    dir: PathBuf,
    state_file: PathBuf,
    client: Client,
    /// The account's address, without a password.
    url: String,
}

impl Abgleich {
    /// Connects nothing yet. Trusts the system's certificates.
    pub fn new(dir: &Path, konto: &Konto, password: &str) -> Result<Self, ServiceError> {
        let roots = klappe_remote::system_roots()?;

        Self::with_roots(dir, konto, password, &roots)
    }

    /// Like `new`, trusting the PEM `roots_pem` instead of the system's certificates: for
    /// tests against a server with a CA of its own.
    #[doc(hidden)]
    pub fn with_roots(
        dir: &Path,
        konto: &Konto,
        password: &str,
        roots_pem: &[u8],
    ) -> Result<Self, ServiceError> {
        let account = Account {
            url: konto.url.clone(),
            user: konto.user.clone(),
            password: password.to_string(),
        };

        Ok(Self {
            dir: dir.to_path_buf(),
            state_file: state_file(dir)?,
            client: Client::new(&account, roots_pem, Trust::Roots)?,
            url: konto.url.clone(),
        })
    }

    /// Does the server take the account? Lists its top folder.
    pub fn check(&self) -> Result<(), ServiceError> {
        self.client.list("")?;

        Ok(())
    }

    /// The names of the folders in server folder `path` (`""` for the top), sorted; none for a
    /// folder that is not there. Hidden folders are left out.
    pub fn folders(&self, path: &str) -> Result<Vec<String>, ServiceError> {
        let entries = self.client.list(path)?.unwrap_or_default();
        let mut names: Vec<String> = entries
            .into_iter()
            .filter(|e| e.kind == klappe_remote::EntryKind::Folder && !e.name.starts_with('.'))
            .map(|e| e.name)
            .collect();
        names.sort();

        Ok(names)
    }

    pub fn make_folder(&self, path: &str) -> Result<(), ServiceError> {
        Ok(self.client.make_folder(path)?)
    }

    /// The server folder the project is linked to, from the state kept for it; `None` if it
    /// is not linked, or was linked under another account.
    pub fn link(&self) -> Result<Option<String>, ServiceError> {
        let state = self.state()?;
        let base = State::new(&self.url);
        let rest = state
            .ziel()
            .strip_prefix(base.ziel())
            .and_then(|r| r.strip_prefix(PATH_SEPARATOR))
            .filter(|r| !r.is_empty());

        Ok(rest.map(unescape))
    }

    /// Links the project to server folder `ziel`, with a new, empty state: the first run then
    /// meets every file as new and deletes nothing.
    pub fn set_link(&self, ziel: &str) -> Result<(), ServiceError> {
        let path = clean(ziel);
        if path.is_empty() {
            return Err(SyncProblem::NoFolder.into());
        }
        let state = State::new(&self.address(&path));

        Ok(write_state(&self.state_file, &state.write()?)?)
    }

    /// The project stays local again; the state is forgotten.
    pub fn unlink(&self) -> Result<(), ServiceError> {
        Ok(remove_state(&self.state_file)?)
    }

    /// One sync run. A plan that would delete too much is not carried out, but returned in
    /// `Lauf::held` for `confirm`.
    pub fn run(&self) -> Result<Lauf, ServiceError> {
        let ctx = self.context()?;
        let planned = plan(&ctx.local, &ctx.remote, &ctx.state, &ctx.ziel, &[]);
        if let Some(refusal) = planned.refused {
            let held = Lauf::held(refusal, planned.held, &ctx.local, &ctx.remote);
            return Ok(Lauf {
                left_out: ctx.left_out,
                ..held
            });
        }

        Job::new(self, ctx).apply(&planned.steps)
    }

    /// Carries out the steps `held` kept back, those still resting on the same files; the
    /// rest waits for the next run (`skipped`).
    pub fn confirm(&self, held: &Lauf) -> Result<Lauf, ServiceError> {
        let Some(kept) = &held.held else {
            return Ok(Lauf::default());
        };
        let ctx = self.context()?;
        let planned = plan(&ctx.local, &ctx.remote, &ctx.state, &ctx.ziel, &[]);
        let now = match planned.refused {
            Some(_) => planned.held,
            None => planned.steps,
        };
        let (valid, left) = kept.still_valid(&now, &ctx.local, &ctx.remote);

        let mut lauf = Job::new(self, ctx).apply(&valid)?;
        lauf.skipped.extend(left);

        Ok(lauf)
    }

    /// The state kept for this project; none is an empty one.
    fn state(&self) -> Result<State, ServiceError> {
        match read_state(&self.state_file) {
            Some(text) => Ok(State::parse(&text)?),
            None => Ok(State::default()),
        }
    }

    /// The state's address of folder `path`. A `%` in a name is written `%25`, so the
    /// state's normal form (which decodes `%XX`) cannot turn `a%20b` into `a b`.
    fn address(&self, path: &str) -> String {
        let path = path.replace('%', "%25");
        format!("{}/{path}", self.url.trim_end_matches(PATH_SEPARATOR))
    }

    /// Lists both sides. A server folder that is not there is made, and counts as empty.
    fn context(&self) -> Result<Context, ServiceError> {
        let Some(path) = self.link()? else {
            return Err(SyncProblem::NotLinked.into());
        };
        let state = self.state()?;
        let local = sync_files(&self.dir)?
            .into_iter()
            .map(|f| Local {
                path: f.path,
                size: f.size,
                hash: f.hash,
            })
            .collect();
        let tree = match list_tree(&self.client, &path)? {
            Some(tree) => tree,
            None => {
                self.client.make_folder(&path)?;
                Default::default()
            }
        };

        Ok(Context {
            ziel: self.address(&path),
            path,
            state,
            local,
            remote: tree.files,
            left_out: tree.left_out,
        })
    }
}

/// `/a//b/` becomes `a/b`.
fn clean(path: &str) -> String {
    let parts: Vec<&str> = path
        .split(PATH_SEPARATOR)
        .filter(|p| !p.is_empty())
        .collect();

    parts.join("/")
}

/// Decodes the `%XX` escapes the state's address holds.
fn unescape(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }

    String::from_utf8_lossy(&out).into_owned()
}
