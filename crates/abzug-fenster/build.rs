// Builds the QML module `io.github.shrippen.abzug` (pages compiled into the binary) and the
// Rust bridge. Kante is loaded from its folder at run time (see main.rs), copied unchanged.
use cxx_qt_build::{CxxQtBuilder, QmlModule};

const PAGES: &[&str] = &[
    "qml/Main.qml",
    "qml/AbzugPage.qml",
    "qml/CardSection.qml",
    "qml/TargetSection.qml",
    "qml/TemplateSection.qml",
    "qml/ProjectSection.qml",
    "qml/RunSection.qml",
    "qml/ResultSection.qml",
    "qml/FolderPick.qml",
    "qml/StopAsk.qml",
    "qml/Texts.qml",
];

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("io.github.shrippen.abzug").qml_files(PAGES))
        .qt_module("Quick")
        .files(["src/bridge.rs"])
        .build();
}
