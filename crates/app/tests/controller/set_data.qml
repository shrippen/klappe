import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// E-19 to E-23: the data from the set through the controller. A phone's file in `unterwegs/vfx/`
// shows as takes of the first shot and as one shooting day; HDRI answered yes suggests the
// checklist point, which the shot needs; taking it over is one undo step and the suggestion
// goes. The template is edited at once outside undo, shown in the config, and a bad action is
// refused with a text. The folder is a copy of the example (made by qml_tests.rs).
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
    function shots() { return JSON.parse(ctl.shotsJson) }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/set-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }

            const shot = shots()[0].id
            const view = sheet()
            if (!view.present || view.faults.length !== 0) {
                return root.fail("the data from the set are not shown: " + ctl.fromSetJson)
            }
            const row = view.shots.find(s => s.shot_id === shot)
            if (!row || row.takes !== 2 || !row.hdri || row.last_slate === "") {
                return root.fail("the shot has no takes from the set: " + ctl.fromSetJson)
            }
            if (view.days.length !== 1 || view.days[0].name !== "DT01" || view.days[0].takes !== 2) {
                return root.fail("the day is not shown: " + JSON.stringify(view.days))
            }

            // HDRI answered yes suggests nothing while the shot does not need the point.
            if (view.suggestions.length !== 0) {
                return root.fail("a point the shot does not need is suggested")
            }
            if (!ctl.setVfxNeed(shot, "hdri", true)) {
                return root.fail("the need was not set: " + ctl.status)
            }
            const suggested = sheet().suggestions
            if (suggested.length !== 1 || suggested[0].point !== "hdri" || suggested[0].shot_id !== shot) {
                return root.fail("the plan's change did not reread the set data: " + JSON.stringify(suggested))
            }

            if (!ctl.takeSetDone(shot, "hdri") || ctl.undoStep !== "SetVfxDone") {
                return root.fail("the point was not taken over: " + ctl.status + " " + ctl.undoStep)
            }
            if (shots().find(s => s.id === shot).vfx_done.join() !== "hdri" || sheet().suggestions.length !== 0) {
                return root.fail("the take-over did not show")
            }
            ctl.undo()
            if (sheet().suggestions.length !== 1) {
                return root.fail("undo did not bring the suggestion back")
            }

            // The template: a new field of one's own, switched, removed; not an undo step.
            const before = ctl.undoStep
            if (!ctl.editSet(JSON.stringify({ action: "add_field", level: "take", label: "Wetter", kind: { type: "text" } }))) {
                return root.fail("the field was not added: " + ctl.status)
            }
            const added = config().fields.find(f => f.label === "Wetter")
            if (!added || !added.own || added.level !== "take" || ctl.undoStep !== before) {
                return root.fail("the field is not in the config: " + ctl.fromSetConfigJson)
            }
            if (!ctl.editSet(JSON.stringify({ action: "switch_field", id: added.id, switch: "required", on: true }))
                    || !config().fields.find(f => f.id === added.id).required) {
                return root.fail("the field was not made required: " + ctl.status)
            }
            if (!ctl.editSet(JSON.stringify({ action: "add_lens", name: "35 mm" })) || config().lenses.length !== 1) {
                return root.fail("the lens was not added")
            }
            // The optics go by the name the config carries, `anamorphic_2` not `anamorphic2`.
            const lens = config().lenses[0]
            if (!ctl.editSet(JSON.stringify({ action: "edit_lens", id: lens.id, name: "35 mm", focal_mm: 35, optics: "anamorphic_2", squeeze: null }))
                    || config().lenses[0].optics !== "anamorphic_2" || config().lenses[0].focal_mm !== 35) {
                return root.fail("the lens was not edited: " + ctl.status + " " + ctl.fromSetConfigJson)
            }
            if (!ctl.editSet(JSON.stringify({ action: "remove_field", id: added.id }))
                    || config().fields.some(f => f.id === added.id)
                    || config().gone.length !== 1 || config().gone[0].kind !== "field") {
                return root.fail("the field was not removed: " + ctl.fromSetConfigJson)
            }
            if (!ctl.editSet(JSON.stringify({ action: "restore", kind: "field", key: added.id }))
                    || !config().fields.some(f => f.id === added.id)) {
                return root.fail("the field did not come back")
            }

            // A bad action and a refusal of the data sheet (a filter name the exports cannot carry) each say why.
            if (ctl.editSet("{\"action\":\"dance\"}") || ctl.status === "") {
                return root.fail("a bad action was not refused with a text")
            }
            ctl.clearStatus()
            if (ctl.editSet(JSON.stringify({ action: "add_filter", name: "a=b" })) || ctl.status === "") {
                return root.fail("a filter name with an equals sign was not refused with a text")
            }

            Qt.exit(0)
        }
    }
}
