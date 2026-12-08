import QtQuick

// The reports (DB-61): one command for each of the controller's `reportList`, with or without a
// project. The command is `report.<id>` (palette), its text the catalogue key of the row; it
// asks for the file in `dialog`. The menu and the palette read `actions`.
Item {
    id: reports

    required property var texts
    required property var controller
    required property var dialog
    /// `controller.reportList()` parsed: `{ id, key }` in the order the menu offers them. Set once;
    /// the list does not depend on the project.
    property var list: []
    /// The ids of the reports that can be written now (`reports_ready` of the project view).
    property var ready: []

    /// One command per report, in the order of `list`.
    property var actions: []

    visible: false
    width: 0
    height: 0

    Instantiator {
        id: made
        model: reports.list
        delegate: CommandAction {
            id: entry
            required property var modelData
            cmd: "report." + modelData.id
            group: "export"
            text: reports.texts.t(modelData.key)
            enabled: reports.controller.loaded && reports.ready.includes(modelData.id)
            onTriggered: reports.dialog.requestReport(modelData.id)
        }
        onObjectAdded: reports.actions = collect()
    }

    function collect() {
        const found = []
        for (let i = 0; i < made.count; i++) {
            // The instantiator counts an object before it hands it out.
            const object = made.objectAt(i)
            if (object) {
                found.push(object)
            }
        }
        return found
    }
}
