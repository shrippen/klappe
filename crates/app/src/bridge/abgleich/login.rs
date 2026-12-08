//! The account of the sync and the server folder: Nextcloud's browser login, another WebDAV
//! server's account, and browsing the server's folders.

use super::{connect, Ctx};
use crate::bridge::q;
use crate::bridge::qobject;
use crate::keystore;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_services::{error_text, write_konto, Abgleich, Konto, Language, NextcloudLogin};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The values of `syncLogin`.
const LOGIN_NEXTCLOUD: &str = "nextcloud";
const LOGIN_SERVER: &str = "server";

/// Nextcloud is asked this often whether the person granted access, for this long.
const POLL_EVERY: Duration = Duration::from_secs(2);
const LOGIN_WAIT: Duration = Duration::from_secs(20 * 60);
/// A wait looks at the cancel flag this often.
const CANCEL_SLICE: Duration = Duration::from_millis(100);

/// The password goes to the keystore, then the account to the project's files; if the second
/// fails the first is undone.
fn keep_account(
    dir: &Path,
    language: Language,
    konto: &Konto,
    password: &str,
) -> Result<(), String> {
    keystore::save(&konto.key(), password).map_err(|e| keystore_text(language, &e))?;

    write_konto(dir, konto).map_err(|e| {
        let _ = keystore::forget(&konto.key());

        error_text(language, &e)
    })
}

pub(super) fn keystore_text(language: Language, error: &keyring::Error) -> String {
    language
        .text("sync.keystoreFailed")
        .replace("{detail}", &error.to_string())
}

/// Waits `POLL_EVERY` in slices; `false` if `cancel` was set meanwhile.
fn pause(cancel: &AtomicBool) -> bool {
    let end = Instant::now() + POLL_EVERY;
    while Instant::now() < end {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        std::thread::sleep(CANCEL_SLICE);
    }

    !cancel.load(Ordering::Relaxed)
}

impl qobject::Controller {
    pub(in crate::bridge) fn sync_login_nextcloud(mut self: Pin<&mut Self>, address: &QString) {
        let Some((dir, language, epoch)) = self.as_mut().sync_base() else {
            return;
        };

        let cancel = Arc::new(AtomicBool::new(false));
        self.as_mut().rust_mut().get_mut().sync.cancel = Some(cancel.clone());
        self.as_mut().set_sync_login(q(LOGIN_NEXTCLOUD));
        self.as_mut().set_sync_message(q(""));

        let address = address.to_string();
        let qt = self.qt_thread();
        self.sync_spawn(
            move || {
                let login =
                    NextcloudLogin::start(address.trim()).map_err(|e| error_text(language, &e))?;

                let url = login.browser_url().to_string();
                if !cancel.load(Ordering::Relaxed) {
                    let _ = qt.queue(move |this| this.sync_browser_url(&q(&url)));
                }

                let start = Instant::now();
                while start.elapsed() < LOGIN_WAIT {
                    let granted = login.poll().map_err(|e| error_text(language, &e))?;
                    if let Some((konto, password)) = granted {
                        keep_account(&dir, language, &konto, &password)?;

                        return Ok(true);
                    }
                    if !pause(&cancel) {
                        return Ok(false);
                    }
                }

                Err(language.text("sync.loginTimeout"))
            },
            move |this, outcome| this.login_done(epoch, outcome),
        );
    }

    pub(in crate::bridge) fn sync_login_cancel(self: Pin<&mut Self>) {
        self.sync_end_login();
    }

    pub(in crate::bridge) fn sync_login_server(
        mut self: Pin<&mut Self>,
        address: &QString,
        user: &QString,
        password: &QString,
    ) {
        let Some((dir, language, epoch)) = self.as_mut().sync_base() else {
            return;
        };

        self.as_mut().set_sync_login(q(LOGIN_SERVER));
        self.as_mut().set_sync_message(q(""));
        let konto = Konto::new(address.to_string().trim(), user.to_string().trim());
        let password = password.to_string();
        self.sync_spawn(
            move || {
                // The server takes the account before anything is kept.
                Abgleich::new(&dir, &konto, &password)
                    .and_then(|a| a.check())
                    .map_err(|e| error_text(language, &e))?;
                keep_account(&dir, language, &konto, &password)?;

                Ok(true)
            },
            move |this, outcome| this.login_done(epoch, outcome),
        );
    }

    /// A login ended: `Ok(true)` with an account kept, `Ok(false)` cancelled.
    fn login_done(mut self: Pin<&mut Self>, epoch: u64, outcome: Result<bool, String>) {
        if self.rust().sync.epoch != epoch {
            return;
        }

        self.as_mut().set_sync_login(q(""));
        match outcome {
            Ok(true) => self.sync_open(),
            Ok(false) => {}
            Err(text) => self.set_sync_message(q(&text)),
        }
    }

    pub(in crate::bridge) fn sync_browse(mut self: Pin<&mut Self>, path: &QString) {
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return;
        };

        self.as_mut().set_sync_message(q(""));
        let path = path.to_string();
        self.folders_on_thread(ctx, path, None);
    }

    pub(in crate::bridge) fn sync_parent(&self, path: &QString) -> QString {
        q(&Abgleich::parent_path(&path.to_string()))
    }

    pub(in crate::bridge) fn sync_make_folder(
        mut self: Pin<&mut Self>,
        parent: &QString,
        name: &QString,
    ) -> QString {
        let path = Abgleich::child_path(&parent.to_string(), &name.to_string());
        let Some(ctx) = self.as_mut().sync_ctx() else {
            return q(&path);
        };

        self.as_mut().set_sync_message(q(""));
        self.folders_on_thread(ctx, path.clone(), Some(path.clone()));

        q(&path)
    }

    /// Lists the folders of `path` into `syncFolders`, after making `make` if given.
    fn folders_on_thread(self: Pin<&mut Self>, ctx: Ctx, path: String, make: Option<String>) {
        let epoch = ctx.epoch;
        let language = ctx.language;
        let shown = path.clone();
        self.sync_spawn(
            move || {
                let listed = connect(&ctx).and_then(|a| {
                    if let Some(new) = &make {
                        a.make_folder(new)?;
                    }

                    a.folders(&path)
                });

                listed.map_err(|e| error_text(language, &e))
            },
            move |mut this, listed| {
                if this.rust().sync.epoch != epoch {
                    return;
                }
                let (folders, failed) = match listed {
                    Ok(folders) => (folders, false),
                    Err(text) => {
                        this.as_mut().set_sync_message(q(&text));
                        (Vec::new(), true)
                    }
                };
                let folders: Vec<_> = folders
                    .iter()
                    .map(|f| serde_json::json!({ "name": f.name, "path": f.path }))
                    .collect();
                let json =
                    serde_json::json!({ "path": shown, "folders": folders, "failed": failed });

                this.set_sync_folders(q(&json.to_string()));
            },
        );
    }
}
