import QtQuick
import io.github.shrippen.klappe
import "lib"

// LH-98, LH-99: the 3D view's wall cut (Y) and the look through the selected shot's camera:
// both make another picture, a turn leaves the camera, the playhead moves the view through it.
Item {
    Watchdog {}
    Controller { id: ctl }

    readonly property string colors: JSON.stringify({ ground: [255, 255, 255], text: [0, 0, 0] })
    readonly property real width3d: 800
    readonly property real height3d: 600

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            if (!ctl.openProject(Qt.resolvedUrl("../../../../testdata/beispiel.klappe"))) {
                return fail("project did not open")
            }
            ctl.toggleView()
            ctl.freeSize(width3d, height3d)
            ctl.freeImage(1, colors)
            if (ctl.freeLook("") !== "") {
                return fail("a new 3D view has nothing on: " + ctl.freeLook(""))
            }

            // Asking changes nothing: FreeView and the header ask on every revision, a new
            // revision would make them ask again without end.
            let revision = ctl.freeRevision
            ctl.freeLook("")
            if (ctl.freeRevision !== revision) {
                return fail("asking for the look made a new 3D revision")
            }

            // The cut: another picture, on and off.
            if (ctl.freeLook("cut") !== "cut" || ctl.freeRevision === revision) {
                return fail("the cut did not switch on")
            }
            revision = ctl.freeRevision
            ctl.freeImage(1, colors)
            if (ctl.freeLook("cut") !== "" || ctl.freeRevision === revision) {
                return fail("the cut did not switch off")
            }
            if (ctl.canUndo) {
                return fail("the cut is an edit")
            }

            // Nothing selected: the first camera serves.
            if (!ctl.freeLook("camera").split(" ").includes("camera")) {
                return fail("no look through the first camera: " + ctl.freeLook(""))
            }
            ctl.freeLook("camera")

            // Through the camera of the selected shot.
            ctl.selectShot(JSON.parse(ctl.shotsJson)[0].id)
            revision = ctl.freeRevision
            if (ctl.freeLook("camera") !== "camera" || ctl.freeRevision === revision) {
                return fail("the view did not go through the camera")
            }
            ctl.freeImage(1, colors)
            if (JSON.parse(ctl.freeFrame()).width !== width3d) {
                return fail("the picture through the camera is not as wide as the view")
            }

            // The playhead moves it.
            revision = ctl.sessionRevision
            ctl.seek(10)
            if (ctl.sessionRevision === revision) {
                return fail("the playhead does not make the view through a camera again")
            }
            if (ctl.freeLook("") !== "camera") {
                return fail("the look through the camera ended by itself")
            }

            // Cut and camera together; a turn leaves the camera only.
            ctl.freeLook("cut")
            if (ctl.freeLook("") !== "cut camera") {
                return fail("cut and camera: " + ctl.freeLook(""))
            }
            ctl.turnView(10, 0)
            if (ctl.freeLook("") !== "cut") {
                return fail("a turn did not leave the camera: " + ctl.freeLook(""))
            }

            // From the plan the look opens the 3D view; ending it returns.
            ctl.freeLook("camera")
            ctl.toggleView()
            if (ctl.viewFree || ctl.freeLook("").split(" ").includes("camera")) {
                return fail("the plan shows a look")
            }
            if (!ctl.freeLook("camera").split(" ").includes("camera") || !ctl.viewFree) {
                return fail("the look from the plan did not open 3D: " + ctl.freeLook(""))
            }
            ctl.freeLook("camera")
            if (ctl.viewFree) {
                return fail("ending the look did not return to the plan")
            }
            ctl.toggleView()

            // Another plan shows: the look ended with the old one, and stays ended.
            ctl.freeLook("camera")
            if (ctl.freeLook("") !== "cut camera") {
                return fail("the camera look did not start again: " + ctl.freeLook(""))
            }
            revision = ctl.sessionRevision
            if (!ctl.addPlan("Leer")) {
                return fail("the plan was not added")
            }
            if (ctl.sessionRevision === revision) {
                return fail("the header is not told that the plan changed")
            }
            if (ctl.freeLook("").split(" ").includes("camera")) {
                return fail("a new plan kept the look: " + ctl.freeLook(""))
            }
            Qt.exit(0)
        }
    }
}
