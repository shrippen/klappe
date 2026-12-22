import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// K-68: the sheet suggests a figure an action line names in capitals: taken in one undo step,
// turned down for good, also after saving and opening again. The folder is a copy of the example
// (made by qml_tests.rs).
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function sheet() { return JSON.parse(ctl.projectJson).sheet }
    function suggested() { return sheet().silent_suggestions.map(f => f.name).join() }
    function present() { return sheet().present.map(f => f.name).join() }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            const folder = base + "/stumm-projekt"
            if (!ctl.openProject(folder)) {
                return root.fail("project did not open: " + ctl.status)
            }
            const graf = ctl.addCharacter("Graf", "G", "red", 0, "")
            ctl.editScript(ctl.scriptText + "\nGRAF tritt ein.\n")
            const scene = JSON.parse(ctl.projectJson).scenes[0].id
            ctl.selectScene(scene)
            if (suggested() !== "Graf") {
                return root.fail("the sheet must suggest the figure: " + ctl.projectJson)
            }

            if (!ctl.addSceneCharacter(scene, graf) || present() !== "Graf" || suggested() !== "") {
                return root.fail("taking must put the figure on the sheet: " + ctl.status)
            }
            ctl.undo()
            if (present() !== "" || suggested() !== "Graf") {
                return root.fail("one undo must bring the suggestion back")
            }

            if (!ctl.excludeSceneCharacter(scene, graf) || suggested() !== "") {
                return root.fail("turning down must drop the suggestion: " + ctl.status)
            }
            if (!ctl.save() || !ctl.openProject(folder)) {
                return root.fail("saving and opening again failed: " + ctl.status)
            }
            ctl.selectScene(scene)
            if (suggested() !== "" || present() !== "") {
                return root.fail("turned down must stay turned down: " + ctl.projectJson)
            }

            Qt.exit(0)
        }
    }
}
