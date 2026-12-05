import QtQuick
import QtTest
import "../../qml/Kante"
import "PlanShapes.js" as PlanShapes

// NF-05: one frame of KanteShapeCanvas with the shapes of 50 figures, 10 cameras and 300
// objects. Run by `make perf`, not `make qml`: a timing needs a quiet machine. The numbers are
// in planung/STAND.md.
TestCase {
    id: tc
    name: "PlanPerf"
    width: 800
    height: 800
    when: windowShown
    visible: true

    readonly property real setM: 40
    readonly property int frames: 20
    // Four times the 16 ms budget of NF-05.
    readonly property int limitMs: 64

    function bigPlan() { return PlanShapes.bigPlan(setM) }

    KanteShapeCanvas {
        id: canvas
        width: 800
        height: 800
        contentWidth: tc.setM
        contentHeight: tc.setM
        gridStep: 1
    }

    // Median milliseconds to set `shapes` and have the canvas paint and render them.
    function frameMs(shapes) {
        const times = []
        canvas.shapes = shapes
        grabImage(canvas)

        for (let i = 0; i < frames; ++i) {
            // A new array each time, as every redraw of the app hands one over.
            const start = Date.now()
            canvas.shapes = shapes.slice()
            grabImage(canvas)
            times.push(Date.now() - start)
        }
        times.sort((a, b) => a - b)
        return times[Math.floor(frames / 2)]
    }

    // Median milliseconds of frames that change how many captions there are, as when a figure
    // enters or leaves during playback: the plan alternates with one object fewer and two
    // captioned marks more.
    function changeMs(shapes) {
        const other = shapes.slice(1)
        other.push({ kind: "circle", points: [2, 2], radius: 0.22, label: "red", text: "X", key: "mark:x1" },
                   { kind: "circle", points: [3, 3], radius: 0.22, label: "red", text: "Y", key: "mark:x2" })
        const times = []
        canvas.shapes = shapes
        grabImage(canvas)

        for (let i = 0; i < frames; ++i) {
            const start = Date.now()
            canvas.shapes = (i % 2 ? shapes : other).slice()
            grabImage(canvas)
            times.push(Date.now() - start)
        }
        times.sort((a, b) => a - b)
        return times[Math.floor(frames / 2)]
    }

    function test_a_frame_with_other_captions_is_fast() {
        const median = changeMs(bigPlan())

        console.log("perf canvas caption change:", median, "ms (median)")
        verify(median < limitMs, "frame took " + median + " ms, limit " + limitMs)
    }

    function test_a_frame_of_the_large_plan_is_fast() {
        const plan = bigPlan()
        // An empty plan still costs the grid and the grab: what a frame has at least.
        const floor = frameMs([])
        const median = frameMs(plan)

        console.log("perf canvas frame:", plan.length, "shapes,", median, "ms (median); empty plan", floor, "ms")
        verify(median < limitMs, "frame took " + median + " ms, limit " + limitMs)
    }
}
