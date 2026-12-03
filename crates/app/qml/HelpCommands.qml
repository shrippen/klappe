import QtQuick

// The Help menu's command (NF-06): F1, the menu or the palette open the overview of the keys.
// It shows the commands it is given: the palette's.
Item {
    id: help

    required property var texts
    /// The palette's commands, `{ id, text, group, keys }`.
    property var commands: []
    property var keyName: sequence => sequence

    readonly property alias keysAction: actKeys
    /// In the order of the palette.
    readonly property var actions: [actKeys]

    visible: false
    width: 0
    height: 0

    CommandAction {
        id: actKeys
        cmd: "help.keys"
        group: "help"
        text: help.texts.t("help.keys")
        shortcut: "F1"
        keys: help.keyName("F1")
        onTriggered: overview.open()
    }

    KeysOverview {
        id: overview
        objectName: "keysOverview"
        texts: help.texts
        commands: help.commands
    }
}
