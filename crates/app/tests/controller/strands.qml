import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// K-43: strands and stamps through the controller: the scene list and the schedule show them, a
// refusal is said, undo takes the last one back. The folder is a copy of the example (made by
// qml_tests.rs).
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function project() { return JSON.parse(ctl.projectJson) }
    function edit(change) { return ctl.editStrand(JSON.stringify(change)) }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/strang-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            const scene = project().scenes[0].id
            if (!edit({ AddStrand: { name: "Liebe", scene: scene } })
                    || !edit({ SetStamp: { scene: scene, stamp: "NEU" } })) {
                return root.fail("the edit was not taken: " + ctl.status)
            }
            const row = () => project().scenes[0]
            if (row().strands[0].name !== "Liebe" || row().stamp !== "NEU" || project().strands[0].scenes !== 1) {
                return root.fail("the list must show them: " + ctl.projectJson)
            }
            if (edit({ AddStrand: { name: "liebe", scene: null } }) || ctl.status === "") {
                return root.fail("a taken name must be refused")
            }
            ctl.undo()
            if (row().stamp !== "" || row().strands.length !== 1) {
                return root.fail("undo takes the stamp off: " + ctl.projectJson)
            }

            Qt.exit(0)
        }
    }
}
