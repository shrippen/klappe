//! `klappe-abzug-fenster`: the window for offloading a memory card (D-70). A program of its
//! own that runs without Klappe and calls nothing but the crate `abzug`.
//!
//! ```text
//! QML (Kante) ─► bridge ─► session ─► settings, cards, disk, plan, offload ─► klappe_abzug
//! ```
//!
//! Offscreen for checks: `QT_QPA_PLATFORM=offscreen` (agent.md: never a visible window in
//! tests).

mod bridge;
mod cards;
mod disk;
mod error;
mod fileurl;
mod offload;
mod plan;
mod session;
mod settings;
#[cfg(test)]
mod testdir;
mod texts;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::path::PathBuf;

const MAIN_QML: &str = "qrc:/qt/qml/io/github/shrippen/abzug/qml/Main.qml";

/// Folder with Kante's QML module, for installs that keep it elsewhere.
const QML_DIR_VAR: &str = "KLAPPE_QML_DIR";

/// Qt 6.12's incremental garbage collector crashes now and then (see the app's QML tests);
/// 0 makes each collection finish in one go.
const GC_LIMIT_VAR: &str = "QV4_GC_TIMELIMIT";

fn main() {
    // Before Qt starts, which reads it once; a value the caller set stays.
    if std::env::var_os(GC_LIMIT_VAR).is_none() {
        std::env::set_var(GC_LIMIT_VAR, "0");
    }

    let mut app = QGuiApplication::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut()
            .set_application_name(&QString::from("Klappe Abzug"));
        app.as_mut()
            .set_organization_name(&QString::from("shrippen"));
    }

    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        for dir in qml_dirs() {
            engine
                .as_mut()
                .add_import_path(&QString::from(dir.to_string_lossy().as_ref()));
        }
        // Without this a broken UI leaves a process without a window that never exits.
        engine
            .as_mut()
            .on_object_creation_failed(|_, url| {
                eprintln!("klappe-abzug-fenster: could not load {}", url.to_qstring());
                std::process::exit(1);
            })
            .release();
        engine.as_mut().load(&QUrl::from(MAIN_QML));
    }

    if let Some(app) = app.as_mut() {
        app.exec();
    }
}

/// Where Kante's QML folder lives: `KLAPPE_QML_DIR`, next to the binary
/// (`../share/klappe/qml`) or, in development, in the app's folder (the one copy of Kante in
/// this repository).
fn qml_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os(QML_DIR_VAR) {
        dirs.push(PathBuf::from(dir));
    }
    if let Some(installed) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.join("../share/klappe/qml")))
    {
        dirs.push(installed);
    }
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/qml"));

    dirs.into_iter()
        .filter(|d| d.join("Kante/qmldir").exists())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The QML module's name and the main page's address must agree, or no window comes up.
    #[test]
    fn main_qml_lies_in_the_module() {
        let build = include_str!("../build.rs");
        let module = build
            .split("QmlModule::new(\"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_default();
        let wanted = format!("qrc:/qt/qml/{}/qml/Main.qml", module.replace('.', "/"));

        assert_eq!(MAIN_QML, wanted);
    }
}
