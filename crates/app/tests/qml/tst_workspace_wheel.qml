import QtQuick
import QtTest
import "../../qml"

// A wheel over a floating column stays there (owner, 05.12.2026): when what is under the pointer
// cannot scroll further (a table at its end, an empty part of the column), the plan behind the
// column must not zoom or move.
TestCase {
    id: tc
    name: "WorkspaceWheel"
    width: 1700
    height: 900
    when: windowShown
    visible: true

    WorkspaceFake { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: windowComponent
        WorkspaceWindow {
            texts: de
            controller: fake
        }
    }

    function initTestCase() {
        Qt.application.organization = "klappe-test"
        Qt.application.domain = "klappe.test"
    }

    readonly property var shotRow: ({
        follows: "", id: "s12-3", number: "12.3", camera: "a", camera_label: "A", size: "medium",
        angle: "eye-level", movement: "static", lens_mm: 50, own_lens_mm: null,
        description: "", props: "", gear: "", crew: "", note: "", axis_jump: false, axis_against: ""
    })

    function make(shot) {
        fake.planJson = JSON.stringify({ width: 20, depth: 13, shapes: [] })
        const win = createTemporaryObject(windowComponent, tc, { width: 1700, height: 900, shot: shot || null })
        verify(win)
        const work = win.workspace
        work.fold("script", false)
        work.fold("shot", false)
        work.shotView = "table"
        waitForRendering(work)
        return work
    }

    // Turns the wheel down a few times over the middle of `column`.
    function wheelOver(work, column) {
        const at = column.mapToItem(work, column.width / 2, column.height * 0.8)
        for (let i = 0; i < 10; ++i) {
            mouseWheel(work, at.x, at.y, 0, -120)
            wait(10)
        }
        wait(100)
    }

    function test_a_wheel_over_the_plan_zooms_it() {
        const work = make()
        const canvas = findChild(work, "planCanvas")
        const zoom = canvas.zoom

        wheelOver(work, findChild(work, "planCanvas"))

        verify(canvas.zoom !== zoom, "the plan zooms under a wheel")
    }

    function test_a_wheel_over_the_shot_column_leaves_the_plan() {
        const work = make()
        const canvas = findChild(work, "planCanvas")
        const view = [canvas.zoom, canvas.panX, canvas.panY]

        wheelOver(work, findChild(work, "shotColumn"))

        compare([canvas.zoom, canvas.panX, canvas.panY], view)
    }

    // D-71: the fields column beside the shot column keeps the wheel too.
    function test_a_wheel_over_the_fields_column_leaves_the_plan() {
        const work = make(tc.shotRow)
        const canvas = findChild(work, "planCanvas")
        const view = [canvas.zoom, canvas.panX, canvas.panY]
        verify(findChild(work, "fieldsColumn").visible)

        // On the column's edge, beside the card, which takes the wheel itself where it sits.
        const column = findChild(work, "fieldsColumn")
        const at = column.mapToItem(work, 2, column.height / 2)
        for (let i = 0; i < 10; ++i) {
            mouseWheel(work, at.x, at.y, 0, -120)
            wait(10)
        }
        wait(100)

        compare([canvas.zoom, canvas.panX, canvas.panY], view)
    }

    function test_a_wheel_over_the_script_column_leaves_the_plan() {
        const work = make()
        const canvas = findChild(work, "planCanvas")
        const view = [canvas.zoom, canvas.panX, canvas.panY]

        wheelOver(work, findChild(work, "scriptColumn"))

        compare([canvas.zoom, canvas.panX, canvas.panY], view)
    }
}
