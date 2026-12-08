import QtQuick

// D-36: "Fountain-Quelltext" in the View menu and the palette. The text of the screenplay shows
// the source with all its marks instead of the printed look. The editor keeps the state
// (`source`) and hands it back; `toggled` names the area ("scriptSource"). Only the flowing
// text of the screenplay has it, the printed pages do not.
Item {
    id: views

    required property var texts
    required property var controller
    property bool locked: false
    property var keyName: sequence => sequence
    /// The open module's id.
    property string module: ""
    /// The screenplay shows its flowing text, not the pages as they print.
    property bool flow: true
    /// The text shows the source as Fountain.
    property bool source: false

    signal toggled(string area, bool shown)

    readonly property alias sourceAction: actSource
    readonly property alias lintAction: actLint
    readonly property alias gotoAction: actGoto
    /// In the order of the palette.
    readonly property var actions: [actSource, actLint, actGoto]

    visible: false
    width: 0
    height: 0

    CommandAction {
        id: actSource
        cmd: "script.source"
        group: "view"
        text: views.texts.t("script.source")
        checkable: true
        checked: views.source
        enabled: views.controller.loaded && !views.locked && views.module === "screenplay" && views.flow
        onToggled: views.toggled("scriptSource", checked)
    }

    // K-23: the bar of the format problems; the area "scriptLint" opens it.
    CommandAction {
        id: actLint
        cmd: "script.lint"
        group: "view"
        text: views.texts.t("lint.find")
        enabled: views.controller.loaded && !views.locked && views.module === "screenplay" && views.flow
        onTriggered: views.toggled("scriptLint", true)
    }

    // K-48: the bar to go to a scene, a page or a minute; the area "scriptGoto" opens it.
    CommandAction {
        id: actGoto
        cmd: "script.goto"
        group: "view"
        text: views.texts.t("goto.find")
        shortcut: "Ctrl+G"
        keyName: views.keyName
        enabled: views.controller.loaded && !views.locked && views.module === "screenplay"
        onTriggered: views.toggled("scriptGoto", true)
    }
}
