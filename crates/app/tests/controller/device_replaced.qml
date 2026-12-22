import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// An unusable device id (broken by qml_tests.rs just before this scenario) is replaced when
// Klappe first needs it, and the header says so.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/geraet-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            if (!ctl.editSet(JSON.stringify({ action: "add_lens", name: "35 mm" }))) {
                return root.fail("the lens was not added: " + ctl.status)
            }
            if (ctl.status.indexOf("geraet.unbrauchbar") < 0) {
                return root.fail("the new device id was not told: " + ctl.status)
            }

            Qt.exit(0)
        }
    }
}
