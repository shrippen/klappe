import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// K-66: quantity and note of an element in the scene on view through the controller: set, refused,
// taken along when the element leaves and back with one undo. The folder is a copy of the example
// (made by qml_tests.rs).
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function project() { return JSON.parse(ctl.projectJson) }

    function glass() {
        const props = project().sheet.categories.find(c => c.category === "prop")
        return props ? props.elements.find(e => e.name === "Weinglas") : undefined
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/menge-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            const scene = project().scenes[0].id
            ctl.selectScene(scene)
            if (!ctl.addElementToScene(scene, "prop", "Weinglas")) {
                return root.fail("the element did not come: " + ctl.status)
            }
            const id = glass().id

            if (!ctl.setElementUse(scene, id, "6", "eins zerbricht")) {
                return root.fail("the use was not taken: " + ctl.status)
            }
            if (glass().count !== 6 || glass().note !== "eins zerbricht") {
                return root.fail("the sheet must say it: " + ctl.projectJson)
            }
            if (ctl.setElementUse(scene, id, "0", "") || ctl.status === "") {
                return root.fail("a count of 0 must be refused")
            }

            ctl.removeSceneElement(scene, id)
            ctl.undo()
            if (!glass() || glass().count !== 6) {
                return root.fail("undo must bring element and use back: " + ctl.projectJson)
            }

            Qt.exit(0)
        }
    }
}
