import QtQuick
import QtTest
import "../../qml/PlanData.js" as PlanData

// PlanData: a new plan keeps every shape that did not change as the same object, so the
// canvas draws only the changed ones again (Kante's scene graph canvas, by object identity).
TestCase {
    name: "PlanData"

    function planText(shapes) {
        return JSON.stringify({ width: 10, depth: 8, shapes: shapes })
    }

    readonly property var wall: ({ kind: "line", points: [0, 0, 4, 0], key: "wall:1", selected: false })
    readonly property var chair: ({ kind: "circle", points: [2, 2], radius: 0.3, key: "object:2", selected: false })

    function test_no_plan_is_null() {
        const kept = PlanData.keeper()
        compare(PlanData.read("", kept), null)
    }

    function test_the_plan_reads_as_given() {
        const kept = PlanData.keeper()
        const plan = PlanData.read(planText([wall, chair]), kept)
        compare(plan.width, 10)
        compare(plan.depth, 8)
        compare(plan.shapes.length, 2)
        compare(plan.shapes[1].radius, 0.3)
    }

    function test_unchanged_shapes_stay_the_same_objects() {
        const kept = PlanData.keeper()
        const first = PlanData.read(planText([wall, chair]), kept)
        const moved = Object.assign({}, chair, { points: [3, 2] })
        const second = PlanData.read(planText([wall, moved]), kept)
        verify(second.shapes[0] === first.shapes[0], "the wall is the same object")
        verify(second.shapes[1] !== first.shapes[1], "the moved chair is a new object")
        compare(second.shapes[1].points[0], 3)
    }

    function test_a_selected_shape_is_a_new_object() {
        const kept = PlanData.keeper()
        const first = PlanData.read(planText([wall, chair]), kept)
        const picked = Object.assign({}, chair, { selected: true })
        const second = PlanData.read(planText([wall, picked]), kept)
        verify(second.shapes[0] === first.shapes[0])
        verify(second.shapes[1] !== first.shapes[1])
        verify(second.shapes[1].selected)
    }

    // Two equal shapes (two grips at one place) are two objects, each kept once.
    function test_equal_shapes_stay_two_objects() {
        const kept = PlanData.keeper()
        const first = PlanData.read(planText([chair, chair]), kept)
        verify(first.shapes[0] !== first.shapes[1])
        const second = PlanData.read(planText([chair, chair]), kept)
        verify(second.shapes[0] === first.shapes[0])
        verify(second.shapes[1] === first.shapes[1])
    }

    // A shape that left the plan is forgotten: coming back, it is a new object.
    function test_a_shape_gone_is_forgotten() {
        const kept = PlanData.keeper()
        const first = PlanData.read(planText([wall, chair]), kept)
        PlanData.read(planText([wall]), kept)
        const third = PlanData.read(planText([wall, chair]), kept)
        verify(third.shapes[1] !== first.shapes[1])
    }
}
