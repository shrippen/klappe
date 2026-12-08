import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The data from the set belong to one project: after a switch, also through close, the window
// shows the new project's files and template, not the kept read of the old one. The folder is a
// copy of the example with a phone's file (made by qml_tests.rs).
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function sheet() { return JSON.parse(ctl.fromSetJson) }
    function config() { return JSON.parse(ctl.fromSetConfigJson) }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/set-wechsel-projekt") || !sheet().present) {
                return root.fail("the project with data did not open: " + ctl.status)
            }
            if (!ctl.editSet(JSON.stringify({ action: "add_lens", name: "35 mm" })) || config().lenses.length !== 1) {
                return root.fail("the lens was not added: " + ctl.status)
            }

            // Another project without data: nothing of the first one stays.
            if (!ctl.createProject(base + "/set-other", "Anderes") || sheet().present || config().lenses.length !== 0) {
                return root.fail("a switch kept the old data: " + ctl.fromSetJson + " " + ctl.fromSetConfigJson)
            }

            // Close, then open the one with data, then close and open the one without.
            if (!ctl.openProject(base + "/set-wechsel-projekt") || !sheet().present || config().lenses.length !== 1) {
                return root.fail("the first project did not come back: " + ctl.fromSetJson)
            }
            if (!ctl.closeProject() || !ctl.openProject(base + "/set-other") || sheet().present || config().lenses.length !== 0) {
                return root.fail("close and open kept the old data: " + ctl.fromSetJson + " " + ctl.fromSetConfigJson)
            }

            Qt.exit(0)
        }
    }
}
