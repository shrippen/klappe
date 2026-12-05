import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// A venue the form does not name is refused, not made a room (Audit 24, Fund 5): the location is
// neither added nor changed, and the status says so.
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
            if (!ctl.createProject(base + "/venue-test", "Ortstest") || !ctl.loaded) {
                return root.fail("project did not open: " + ctl.status)
            }

            const site = "[\"\",\"\",\"\"]"
            if (ctl.addLocation("Garten", "garden", "8", "6", "3", site) !== "") {
                return root.fail("an unknown venue must not add a location")
            }
            if (ctl.status === "") {
                return root.fail("a refused venue must say so")
            }

            const id = ctl.addLocation("Halle", "outdoor", "8", "6", "", site)
            if (id === "") {
                return root.fail("a named venue must go through: " + ctl.status)
            }
            if (ctl.editLocation(id, "Halle", "garden", "8", "6", "3", site)) {
                return root.fail("an unknown venue must not change a location")
            }

            Qt.exit(0)
        }
    }
}
