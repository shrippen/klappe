//! The WebDAV sync of the open project (D-73): the button's state, the runs, the conflicts and
//! the plan a run kept back. Everything slow runs on a thread of its own, like the material's
//! reading; the window shows `syncState` meanwhile and typing never waits.
//!
//! ```text
//! save, open, "sync now" ──▶ sync_now ──▶ thread: password from keystore, Abgleich::run
//!                                           └─▶ queue: state, conflicts, held plan
//!                                               └─▶ a download: check_outside takes it over
//! ```
//! The password is read from the keystore on the thread and handed to `Abgleich`; it is in no
//! property.

mod login;

use super::q;
use super::qobject;
use crate::keystore;
use crate::sync::{
    account_text, conflicts_json, held_json, run_result, state_of, Begin, Gate, RunResult,
    STATE_BUSY, STATE_ERROR, STATE_OFFLINE, STATE_OK,
};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{
    error_text, read_konto, remove_konto, Abgleich, Keep, Konto, Language, Lauf, ServiceError,
};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// What the sync holds apart from the properties QML reads.
#[derive(Default)]
pub struct SyncHold {
    gate: Gate,
    /// Counts the projects and logins that came and went: what a thread brings back for an
    /// older one is dropped.
    epoch: u64,
    /// The run whose plan waits for `syncConfirm`.
    kept: Option<Lauf>,
    /// Set to end the wait of a Nextcloud login.
    cancel: Option<Arc<AtomicBool>>,
}

/// What a thread works on: the project, its account and the words it answers in.
struct Ctx {
    dir: PathBuf,
    konto: Konto,
    language: Language,
    epoch: u64,
}

/// What a run does.
enum Work {
    Run,
    Resolve(Vec<(String, Keep)>),
    Confirm(Lauf),
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Pick {
    Mine,
    Theirs,
}

#[derive(Deserialize)]
struct Choice {
    path: String,
    keep: Pick,
}

/// `Abgleich` for the account with the password the keystore holds; without one the server
/// refuses the login, which is what a listing then shows.
fn connect(ctx: &Ctx) -> Result<Abgleich, ServiceError> {
    let password = keystore::load(&ctx.konto.key()).unwrap_or_default();

    Abgleich::new(&ctx.dir, &ctx.konto, &password)
}

fn run_work(ctx: &Ctx, work: Work) -> RunResult {
    let Some(password) = keystore::load(&ctx.konto.key()) else {
        return RunResult::NoPassword;
    };
    let result = Abgleich::new(&ctx.dir, &ctx.konto, &password).and_then(|a| match work {
        Work::Run => a.run(),
        Work::Confirm(held) => a.confirm(&held),
        Work::Resolve(choices) => {
            for (path, keep) in choices {
                a.resolve(&path, keep)?;
            }

            a.run()
        }
    });

    run_result(ctx.language, result)
}

fn now_ms() -> f64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);

    since.map_or(0.0, |d| d.as_millis() as f64)
}

impl qobject::Controller {
    /// The project's folder and account; `None` without a project or an account.
    fn sync_ctx(mut self: Pin<&mut Self>) -> Option<Ctx> {
        let language = self.rust().language;
        let epoch = self.rust().sync.epoch;
        let dir = self.as_mut().session()?.dir().to_path_buf();
        let konto = match read_konto(&dir) {
            Ok(konto) => konto?,
            Err(e) => {
                self.say(error_text(language, &e));
                return None;
            }
        };

        Some(Ctx {
            dir,
            konto,
            language,
            epoch,
        })
    }

    /// The project's folder, the words and the epoch, for a login: there is no account yet.
    fn sync_base(self: Pin<&mut Self>) -> Option<(PathBuf, Language, u64)> {
        let language = self.rust().language;
        let epoch = self.rust().sync.epoch;
        let dir = self.session()?.dir().to_path_buf();

        Some((dir, language, epoch))
    }

    /// Ends the wait for a login. The thread's late answer is dropped: the epoch moves on.
    fn sync_end_login(mut self: Pin<&mut Self>) {
        let hold = &mut self.as_mut().rust_mut().get_mut().sync;
        hold.epoch += 1;
        if let Some(cancel) = hold.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.set_sync_login(q(""));
    }

    /// Runs `work` on a thread of its own and hands the result to `done` on the Qt thread.
    fn sync_spawn<T: Send + 'static>(
        self: Pin<&mut Self>,
        work: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(Pin<&mut Self>, T) + Send + 'static,
    ) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let outcome = work();

            // Fails only when the window is gone; then nobody reads the result.
            let _ = qt.queue(move |this| done(this, outcome));
        });
    }

    /// The project went or changed: forgets what the sync showed and ends a login.
    pub(super) fn sync_reset(mut self: Pin<&mut Self>) {
        {
            let hold = &mut self.as_mut().rust_mut().get_mut().sync;
            hold.epoch += 1;
            hold.kept = None;
            if let Some(cancel) = hold.cancel.take() {
                cancel.store(true, Ordering::Relaxed);
            }
        }
        self.as_mut().set_sync_state(q(""));
        self.as_mut().set_sync_account(q(""));
        self.as_mut().set_sync_folder(q(""));
        self.as_mut().set_sync_last(0.0);
        self.as_mut().set_sync_conflicts(q(""));
        self.as_mut().set_sync_held(q(""));
        self.as_mut().set_sync_folders(q(""));
        self.as_mut().set_sync_login(q(""));
        self.as_mut().set_sync_message(q(""));
    }

    pub(super) fn sync_open(mut self: Pin<&mut Self>) {
        self.as_mut().sync_reset();
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return;
        };

        self.as_mut()
            .set_sync_account(q(&account_text(&ctx.konto.url, &ctx.konto.user)));
        let epoch = ctx.epoch;
        let language = ctx.language;
        // Reads the link from the state kept for the project; nothing goes over the network.
        self.sync_spawn(
            move || {
                let link = Abgleich::new(&ctx.dir, &ctx.konto, "").and_then(|a| a.link());

                link.map_err(|e| error_text(language, &e))
            },
            move |mut this, link| {
                if this.rust().sync.epoch != epoch {
                    return;
                }
                match link {
                    Ok(Some(folder)) => {
                        this.as_mut().set_sync_folder(q(&folder));
                        this.sync_now();
                    }
                    Ok(None) => {}
                    Err(text) => {
                        this.as_mut().set_sync_state(q(STATE_ERROR));
                        this.say(text);
                    }
                }
            },
        );
    }

    /// Syncs, if the project is linked to a folder; else nothing. Also what a save calls.
    pub(super) fn sync_now(mut self: Pin<&mut Self>) {
        self.as_mut().sync_go(Work::Run);
    }

    fn sync_go(mut self: Pin<&mut Self>, work: Work) {
        if self.sync_folder().is_empty() {
            return;
        }
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return;
        };

        // A kept plan or a choice cannot wait for the run that is going: it would be lost.
        let hold = &mut self.as_mut().rust_mut().get_mut().sync;
        if !matches!(work, Work::Run) && hold.gate.is_running() {
            return;
        }
        if hold.gate.begin() == Begin::Queued {
            return;
        }

        self.as_mut().set_sync_state(q(STATE_BUSY));
        let epoch = ctx.epoch;
        self.sync_spawn(
            move || run_work(&ctx, work),
            move |this, result| this.sync_done(epoch, result),
        );
    }

    /// A run ended: shows its result, takes over what it downloaded, and runs again if one
    /// was asked for meanwhile.
    fn sync_done(mut self: Pin<&mut Self>, epoch: u64, result: RunResult) {
        let again = self.as_mut().rust_mut().get_mut().sync.gate.finish();
        if self.rust().sync.epoch != epoch {
            if again {
                self.sync_now();
            }
            return;
        }

        match result {
            RunResult::Done(lauf) => self.as_mut().sync_show(lauf),
            RunResult::NoPassword => {
                let language = self.rust().language;
                self.as_mut().set_sync_state(q(STATE_ERROR));
                self.as_mut().say(language.text("sync.relogin"));
            }
            RunResult::Failed { offline: true, .. } => {
                self.as_mut().set_sync_state(q(STATE_OFFLINE));
            }
            RunResult::Failed { text, .. } => {
                self.as_mut().set_sync_state(q(STATE_ERROR));
                self.as_mut().say(text);
            }
        }
        if again {
            self.sync_now();
        }
    }

    fn sync_show(mut self: Pin<&mut Self>, lauf: Lauf) {
        let held = lauf.held.as_ref().map(held_json).unwrap_or_default();
        self.as_mut()
            .set_sync_conflicts(q(&conflicts_json(&lauf.conflicts)));
        self.as_mut().set_sync_held(q(&held));
        self.as_mut().set_sync_state(q(state_of(&lauf)));
        self.as_mut().set_sync_last(now_ms());

        // Names the server holds but Klappe leaves out: told, as they keep deletes here back.
        if !lauf.left_out.is_empty() {
            let language = self.rust().language;
            let names = lauf.left_out.join(", ");
            let text = language.text("sync.leftOut").replace("{names}", &names);
            self.as_mut().say(text);
        }

        let downloaded = lauf.down > 0;
        let hold = &mut self.as_mut().rust_mut().get_mut().sync;
        hold.kept = lauf.held.is_some().then_some(lauf);

        // The open project takes over what came down, asking as it does for any change from
        // outside.
        if downloaded {
            self.check_outside();
        }
    }

    pub(super) fn sync_resolve(mut self: Pin<&mut Self>, choices: &QString) {
        let Ok(choices) = serde_json::from_str::<Vec<Choice>>(&choices.to_string()) else {
            return;
        };
        let keeps = choices
            .into_iter()
            .map(|c| {
                let keep = match c.keep {
                    Pick::Mine => Keep::Mine,
                    Pick::Theirs => Keep::Theirs,
                };

                (c.path, keep)
            })
            .collect();

        self.as_mut().sync_go(Work::Resolve(keeps));
    }

    pub(super) fn sync_confirm(mut self: Pin<&mut Self>) {
        let Some(kept) = self.as_mut().rust_mut().get_mut().sync.kept.take() else {
            return;
        };

        self.as_mut().set_sync_held(q(""));
        self.sync_go(Work::Confirm(kept));
    }

    pub(super) fn sync_discard(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().get_mut().sync.kept = None;
        self.as_mut().set_sync_held(q(""));
        if self.sync_state().to_string() == crate::sync::STATE_HELD {
            self.set_sync_state(q(STATE_OK));
        }
    }

    pub(super) fn sync_logout(mut self: Pin<&mut Self>) {
        let language = self.rust().language;
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return;
        };

        let mut failed = remove_konto(&ctx.dir)
            .err()
            .map(|e| error_text(language, &e));
        if let Err(e) = keystore::forget(&ctx.konto.key()) {
            failed = failed.or_else(|| {
                Some(
                    language
                        .text("sync.keystoreFailed")
                        .replace("{detail}", &e.to_string()),
                )
            });
        }

        self.as_mut().sync_reset();
        if let Some(text) = failed {
            self.say(text);
        }
    }

    /// Links the project to server folder `path` and syncs.
    pub(super) fn sync_choose(mut self: Pin<&mut Self>, path: &QString) {
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return;
        };

        let path = path.to_string();
        let epoch = ctx.epoch;
        let language = ctx.language;
        self.as_mut().set_sync_message(q(""));
        self.sync_spawn(
            move || {
                let linked = connect(&ctx).and_then(|a| {
                    a.set_link(&path)?;

                    a.link()
                });

                linked.map_err(|e| error_text(language, &e))
            },
            move |mut this, linked| {
                if this.rust().sync.epoch != epoch {
                    return;
                }
                match linked {
                    Ok(folder) => {
                        this.as_mut()
                            .set_sync_folder(q(&folder.unwrap_or_default()));
                        this.sync_now();
                    }
                    Err(text) => this.set_sync_message(q(&text)),
                }
            },
        );
    }
}
