import QtQuick
import io.github.shrippen.klappe
import "lib"

// A refused change of a shot or an answer is told and the view is painted again, like every
// other change: a drag preview on the plan is gone after it (Audit 24, Fund 4).
Item {
    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // Shows a preview, runs `refuse` (it must return false) and tells if the preview went.
    function check(name, refuse) {
        const project = ctl.planJson
        ctl.setTool("rect", "")
        ctl.drag(0.5, 0.5, 3.5, 2.5, false)
        if (ctl.planJson === project) {
            return fail(name + ": the drag showed no preview")
        }
        if (refuse()) {
            return fail(name + ": the change was not refused")
        }
        if (ctl.status === "") {
            return fail(name + ": the refusal was not told")
        }
        if (ctl.planJson !== project) {
            return fail(name + ": the view was not painted again")
        }
        return true
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return fail("project did not open: " + ctl.status)
            }
            if (!check("shot field", () => ctl.editShot("nope", "lens", "50"))
                || !check("shot list", () => ctl.deleteShot("nope"))
                || !check("answer", () => ctl.answerQuestion("scene", "nope", 99))) {
                return
            }
            Qt.exit(0)
        }
    }
}
