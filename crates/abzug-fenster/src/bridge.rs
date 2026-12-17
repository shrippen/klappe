//! The QML-facing controller. Thin: every call goes to the `Session`, every result comes back
//! as a property (JSON for lists). The run goes on a thread of its own; its steps are queued
//! to the Qt thread, so the window never waits for the disks.
//!
//! cxx-qt generates C++ glue with `unsafe` blocks; the workspace lint is relaxed for this file
//! only (agent.md allows `unsafe` in the cxx-qt bridge).
#![allow(unsafe_code)]

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// The catalogue of the system's language, as JSON.
        #[qproperty(QString, texts)]
        /// `idle`, `running` or `finished`.
        #[qproperty(QString, state)]
        /// `[{ name, path }]`: the volumes found.
        #[qproperty(QString, cards_json, cxx_name = "cardsJson")]
        /// `{ path, name, files, bytes }` of the card chosen, `null` for none.
        #[qproperty(QString, card_json, cxx_name = "cardJson")]
        /// `[{ path, free, missing }]`; `free` is bytes or `null`.
        #[qproperty(QString, targets_json, cxx_name = "targetsJson")]
        #[qproperty(QString, template_text, cxx_name = "templateText")]
        /// Whether camera proxies go to a folder `Proxy` beside their original.
        #[qproperty(bool, proxy_folder, cxx_name = "proxyFolder")]
        /// `{ example, fault }`; `fault` is `null`, `empty`, `syntax`, `climbs` or `absolute`.
        #[qproperty(QString, preview_json, cxx_name = "previewJson")]
        /// `{ path, valid }`, `null` for no project.
        #[qproperty(QString, project_json, cxx_name = "projectJson")]
        /// The catalogue key of what keeps the run from starting; empty when it can start.
        #[qproperty(QString, gap)]
        /// The settings file that could not be read, empty when it could.
        #[qproperty(QString, settings_notice, cxx_name = "settingsNotice")]
        /// The last step of the run: `{ phase, file, files, name, bytes_done, bytes_total,
        /// bytes_per_s, left_s }`.
        #[qproperty(QString, progress_json, cxx_name = "progressJson")]
        /// The end of the run: `{ state, error, files, bytes, copied, skipped, conflicts,
        /// failures, problems }`; `state` is `ok`, `conflict` or `failed`.
        #[qproperty(QString, outcome_json, cxx_name = "outcomeJson")]
        type Controller = super::ControllerRust;

        /// Looks for cards again and updates the free space of the targets.
        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        /// Takes the folder (`file://` URL or path) as the card.
        #[qinvokable]
        #[cxx_name = "chooseCard"]
        fn choose_card(self: Pin<&mut Self>, folder: &QString);

        #[qinvokable]
        #[cxx_name = "setCardName"]
        fn set_card_name(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        #[cxx_name = "addTarget"]
        fn add_target(self: Pin<&mut Self>, folder: &QString);

        #[qinvokable]
        #[cxx_name = "removeTarget"]
        fn remove_target(self: Pin<&mut Self>, index: i32);

        #[qinvokable]
        #[cxx_name = "setTemplate"]
        fn set_template(self: Pin<&mut Self>, text: &QString);

        /// `sorted`: camera proxies go to a folder `Proxy`, otherwise they stay beside.
        #[qinvokable]
        #[cxx_name = "setProxies"]
        fn set_proxies(self: Pin<&mut Self>, sorted: bool);

        /// An empty folder takes the project away.
        #[qinvokable]
        #[cxx_name = "setProject"]
        fn set_project(self: Pin<&mut Self>, folder: &QString);

        /// Starts the run; nothing happens while a gap is open or a run is going.
        #[qinvokable]
        fn start(self: Pin<&mut Self>);

        /// Back to the page after a finished run.
        #[qinvokable]
        fn again(self: Pin<&mut Self>);
    }

    // The run's steps come from a thread of its own.
    impl cxx_qt::Threading for Controller {}
}

use crate::fileurl;
use crate::session::{Outcome, Session, Update};
use crate::texts::Language;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use klappe_abzug::ProxyPlace;
use std::path::PathBuf;

const STATE_IDLE: &str = "idle";
const STATE_RUNNING: &str = "running";
const STATE_FINISHED: &str = "finished";

fn q(text: &str) -> QString {
    QString::from(text)
}

fn json_of<T: serde::Serialize>(value: &T) -> QString {
    q(&serde_json::to_string(value).unwrap_or_default())
}

pub struct ControllerRust {
    session: Session,
    texts: QString,
    state: QString,
    cards_json: QString,
    card_json: QString,
    targets_json: QString,
    template_text: QString,
    proxy_folder: bool,
    preview_json: QString,
    project_json: QString,
    gap: QString,
    settings_notice: QString,
    progress_json: QString,
    outcome_json: QString,
}

impl Default for ControllerRust {
    fn default() -> Self {
        let mut session = Session::system();
        session.refresh();
        let view = session.view();

        Self {
            texts: q(Language::system().json()),
            state: q(STATE_IDLE),
            cards_json: q(&view.cards),
            card_json: q(&view.card),
            targets_json: q(&view.targets),
            template_text: q(session.template()),
            proxy_folder: session.proxies() == ProxyPlace::Subfolder,
            preview_json: q(&view.preview),
            project_json: q(&view.project),
            gap: q(&view.gap),
            settings_notice: q(&view.notice),
            progress_json: QString::default(),
            outcome_json: QString::default(),
            session,
        }
    }
}

impl qobject::Controller {
    /// Shows what the session knows now.
    fn show(mut self: Pin<&mut Self>) {
        let view = self.rust().session.view();
        let template = q(self.rust().session.template());
        let proxy_folder = self.rust().session.proxies() == ProxyPlace::Subfolder;

        self.as_mut().set_cards_json(q(&view.cards));
        self.as_mut().set_card_json(q(&view.card));
        self.as_mut().set_targets_json(q(&view.targets));
        self.as_mut().set_template_text(template);
        self.as_mut().set_proxy_folder(proxy_folder);
        self.as_mut().set_preview_json(q(&view.preview));
        self.as_mut().set_project_json(q(&view.project));
        self.as_mut().set_gap(q(&view.gap));
        self.set_settings_notice(q(&view.notice));
    }

    fn running(&self) -> bool {
        self.state().to_string() == STATE_RUNNING
    }

    pub(super) fn refresh(mut self: Pin<&mut Self>) {
        if self.running() {
            return;
        }
        self.as_mut().rust_mut().get_mut().session.refresh();
        self.show();
    }

    pub(super) fn choose_card(mut self: Pin<&mut Self>, folder: &QString) {
        if self.running() {
            return;
        }
        let path = fileurl::to_path(&folder.to_string());
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .choose_card(&path);
        self.show();
    }

    pub(super) fn set_card_name(mut self: Pin<&mut Self>, name: &QString) {
        if self.running() {
            return;
        }
        let name = name.to_string();
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .set_card_name(&name);
        self.show();
    }

    pub(super) fn add_target(mut self: Pin<&mut Self>, folder: &QString) {
        if self.running() {
            return;
        }
        let path = fileurl::to_path(&folder.to_string());
        self.as_mut().rust_mut().get_mut().session.add_target(&path);
        self.show();
    }

    pub(super) fn remove_target(mut self: Pin<&mut Self>, index: i32) {
        let Ok(index) = usize::try_from(index) else {
            return;
        };
        if self.running() {
            return;
        }
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .remove_target(index);
        self.show();
    }

    pub(super) fn set_template(mut self: Pin<&mut Self>, text: &QString) {
        if self.running() {
            return;
        }
        let text = text.to_string();
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .set_template(&text);
        self.show();
    }

    pub(super) fn set_proxies(mut self: Pin<&mut Self>, sorted: bool) {
        if self.running() {
            return;
        }
        let place = match sorted {
            true => ProxyPlace::Subfolder,
            false => ProxyPlace::Beside,
        };
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .set_proxies(place);
        self.show();
    }

    pub(super) fn set_project(mut self: Pin<&mut Self>, folder: &QString) {
        if self.running() {
            return;
        }
        let text = folder.to_string();
        let path: Option<PathBuf> = (!text.is_empty()).then(|| fileurl::to_path(&text));
        self.as_mut()
            .rust_mut()
            .get_mut()
            .session
            .set_project(path.as_deref());
        self.show();
    }

    pub(super) fn start(mut self: Pin<&mut Self>) {
        if self.running() {
            return;
        }
        // The plan as it is now, not as the page last showed it.
        let Some(run) = self.rust().session.begin() else {
            self.show();
            return;
        };
        self.as_mut().set_progress_json(QString::default());
        self.as_mut().set_outcome_json(QString::default());
        self.as_mut().set_state(q(STATE_RUNNING));

        // The thread ends with the run; closing the window mid-run ends the process.
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let outcome = run.go(&mut |update: Update| {
                let json = json_of(&update);
                // Fails only when the window is gone; then nobody reads the step.
                let _ = qt.queue(move |mut this| this.as_mut().set_progress_json(json));
            });
            let _ = qt.queue(move |this| this.finish(&outcome));
        });
    }

    fn finish(mut self: Pin<&mut Self>, outcome: &Outcome) {
        self.as_mut().set_outcome_json(json_of(outcome));
        self.set_state(q(STATE_FINISHED));
    }

    pub(super) fn again(mut self: Pin<&mut Self>) {
        if self.running() {
            return;
        }
        self.as_mut().set_state(q(STATE_IDLE));
        self.refresh();
    }
}
