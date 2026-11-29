import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// D-55: the VFX checklist through the controller. The project view lists the standard points
// in the window's language; a shot's effect, needs and done points are each one undo step and
// show in the shot row; the project's list is added to, renamed and cleaned up, and a point a
// shot needs is refused with the service's text. The folder is a copy of the example (made by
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
    function shots() { return JSON.parse(ctl.shotsJson) }
    function row(id) { return shots().find(s => s.id === id) }
    function names() { return project().vfx.map(p => p.name) }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/vfx-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }

            const standard = project().vfx
            if (standard.length !== 10 || standard[0].id !== "clean-plate" || standard[0].name === "" || standard[0].name.startsWith("vfx.")) {
                return root.fail("the standard list is not in the project view: " + JSON.stringify(standard))
            }

            const shot = shots()[0].id
            if (!ctl.editShot(shot, "vfx_effect", "Glas ersetzen") || row(shot).vfx_effect !== "Glas ersetzen") {
                return root.fail("the effect was not set: " + ctl.status)
            }
            if (ctl.undoStep !== "EditShot") {
                return root.fail("the effect is one EditShot step, not " + ctl.undoStep)
            }

            if (ctl.setVfxDone(shot, "screen", true)) {
                return root.fail("a point the shot does not need must not be done")
            }
            ctl.clearStatus()

            if (!ctl.setVfxNeed(shot, "screen", true) || row(shot).vfx_needs.join() !== "screen" || ctl.undoStep !== "SetVfxNeed") {
                return root.fail("the need was not set: " + ctl.status + " " + ctl.undoStep)
            }
            if (!ctl.setVfxDone(shot, "screen", true) || row(shot).vfx_done.join() !== "screen" || ctl.undoStep !== "SetVfxDone") {
                return root.fail("the point was not ticked: " + ctl.status + " " + ctl.undoStep)
            }

            // A point a shot needs stays: the refusal is the service's text.
            if (ctl.removeVfxPoint("screen")) {
                return root.fail("a point a shot needs must not be removed")
            }
            if (ctl.status === "") {
                return root.fail("the refusal has no text")
            }
            ctl.clearStatus()

            // A need taken back is no longer done.
            if (!ctl.setVfxNeed(shot, "screen", false) || row(shot).vfx_needs.length !== 0 || row(shot).vfx_done.length !== 0) {
                return root.fail("taking the need back must clear done: " + JSON.stringify(row(shot)))
            }

            // The project's list: add, rename, remove; each an undo step.
            const id = ctl.addVfxPoint("Stunt-Doppel")
            if (id === "" || project().vfx.length !== 11 || names()[10] !== "Stunt-Doppel" || ctl.undoStep !== "AddVfxPoint") {
                return root.fail("the point was not added: " + ctl.status + " " + ctl.undoStep)
            }
            if (ctl.addVfxPoint("   ") !== "") {
                return root.fail("a point needs a name")
            }
            ctl.clearStatus()
            if (!ctl.renameVfxPoint(id, "Double") || names()[10] !== "Double" || ctl.undoStep !== "EditVfxPoint") {
                return root.fail("the point was not renamed: " + ctl.status)
            }
            if (!ctl.removeVfxPoint(id) || project().vfx.length !== 10 || ctl.undoStep !== "RemoveVfxPoint") {
                return root.fail("the point was not removed: " + ctl.status)
            }
            ctl.undo()
            if (project().vfx.length !== 11) {
                return root.fail("undo must bring the point back")
            }
            Qt.exit(0)
        }
    }
}
