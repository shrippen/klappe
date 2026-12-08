import QtQuick

// DB-72, K-07, K-09: the screenplay as a file of another program, one command and one file
// dialog for each format of the controller's `scriptFormats`, with or without a project. The command is
// `export.script<extension>` (palette), its text the catalogue's `script.<id>`; the menu and
// the palette read `actions`.
Item {
    id: files

    required property var texts
    required property var controller
    /// `controller.scriptFormats()` parsed: `{ id, extension }` in the order the menu offers them. Set
    /// once; the list does not depend on the project.
    property var formats: []
    property var parentWindow: null

    /// One command per format, in the order of `formats`.
    property var actions: []

    visible: false
    width: 0
    height: 0

    Instantiator {
        id: made
        model: files.formats
        delegate: QtObject {
            id: entry
            required property var modelData
            readonly property var action: CommandAction {
                cmd: "export.script" + entry.modelData.extension
                group: "export"
                text: files.texts.t("script." + entry.modelData.id)
                enabled: files.controller.loaded
                onTriggered: dialog.request()
            }
            readonly property var dialog: ScriptFileDialog {
                objectName: "script" + entry.modelData.id.charAt(0).toUpperCase() + entry.modelData.id.slice(1) + "Dialog"
                texts: files.texts
                controller: files.controller
                format: entry.modelData
                parentWindow: files.parentWindow
            }
        }
        onObjectAdded: files.actions = collect()
    }

    function collect() {
        const found = []
        for (let i = 0; i < made.count; i++) {
            // The instantiator counts an object before it hands it out.
            const object = made.objectAt(i)
            if (object) {
                found.push(object.action)
            }
        }
        return found
    }
}
