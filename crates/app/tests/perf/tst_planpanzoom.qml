import QtQuick
import QtTest
import "../../qml"
import "../../qml/Kante"
import "../qml"
import "PlanShapes.js" as PlanShapes

// NF-05: time per frame while the large plan (as tst_planperf) is panned, zoomed and a box is
// dragged over it, offscreen. A step is the change plus a grab of the item, which makes it
// paint and render (as tst_planperf does). Run by `make perf`; the numbers are the point, the
// limit only catches gross regressions.
TestCase {
    id: tc
    name: "PlanPanZoom"
    width: 800
    height: 800
    when: windowShown
    visible: true

    readonly property real setM: 40
    readonly property int steps: 30
    // Four times the 16 ms budget of NF-05.
    readonly property int limitMs: 64
    // Pixels per pan step and zoom factor per step.
    readonly property real panPx: 12
    readonly property real zoomFactor: 1.05
    // The box drag from corner to corner, in pixels.
    readonly property real boxFrom: 10
    readonly property real boxTo: 790

    KanteShapeCanvas {
        id: canvas
        width: 800
        height: 800
        contentWidth: tc.setM
        contentHeight: tc.setM
        gridStep: 1
    }

    QtObject {
        id: fake
        property bool loaded: true
        property string planJson: ""
        property string selectedKey: ""
        property int selectedCount: 0
        property bool extendSelection: false
        property bool lassoSelection: false
        property var plans: []
        property int step: 0
        property var seen: []

        // The first pass records where the box is, the second hands back the plan the real
        // controller would: the box drawn and what it holds marked selected.
        function drag(fromX, fromY, x, y, done) {
            if (plans.length === 0) {
                seen.push([fromX, fromY, x, y])
                return true
            }
            planJson = plans[Math.min(step++, plans.length - 1)]
            return true
        }
        function place(x, y) { return true }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: areaComponent
        PlanArea {
            width: 800
            height: 800
            controller: fake
            texts: de
            tool: "select"
        }
    }

    function report(what, times) {
        times.sort((a, b) => a - b)
        const median = times[Math.floor(times.length / 2)]
        const worst = times[times.length - 1]
        console.log("perf " + what + " median " + median.toFixed(1) + " ms worst " + worst.toFixed(1) + " ms")
        verify(median < limitMs, what + " median " + median + " ms, limit " + limitMs)
    }

    // Milliseconds of `change(i)` plus the paint of `item`, for each of the steps.
    function measure(item, change) {
        const times = []
        for (let i = 0; i < steps; ++i) {
            const start = Date.now()
            change(i)
            grabImage(item)
            times.push(Date.now() - start)
        }
        return times
    }

    function init() {
        canvas.visible = true
        canvas.shapes = PlanShapes.bigPlan(setM)
        canvas.fit()
        grabImage(canvas)
    }

    function test_pan() {
        // Zoomed to 3x so that the pan moves shapes in and out of view, as it does at work.
        canvas._zoomAt(400, 400, 3)
        grabImage(canvas)

        // Right and down for the first half, back for the second.
        report("pan", measure(canvas, i => {
            const d = i < steps / 2 ? panPx : -panPx
            canvas._pan(d, d)
        }))
    }

    function test_zoom() {
        // In for the first half, out for the second, about a point off the middle.
        report("zoom", measure(canvas, i => canvas._zoomAt(250, 300, i < steps / 2 ? zoomFactor : 1 / zoomFactor)))
    }

    // The plan with the box from corner to corner drawn and the shapes whose first point is
    // inside it marked selected.
    function boxPlan(shapes, box) {
        const [x0, y0, x1, y1] = box
        const lox = Math.min(x0, x1)
        const hix = Math.max(x0, x1)
        const loy = Math.min(y0, y1)
        const hiy = Math.max(y0, y1)
        const out = shapes.map(s => {
            const inside = s.points[0] >= lox && s.points[0] <= hix && s.points[1] >= loy && s.points[1] <= hiy
            return inside ? Object.assign({}, s, { selected: true }) : s
        })
        out.push({ kind: "polygon", points: [x0, y0, x1, y0, x1, y1, x0, y1], label: "accent",
                   fill: "tint", stroke: "dashed", key: "box" })
        return JSON.stringify({ width: setM, depth: setM, shapes: out })
    }

    function moveTo(area, i) {
        const p = boxFrom + (boxTo - boxFrom) * (i + 1) / steps
        mouseMove(area, p, p, 0, Qt.LeftButton)
    }

    function test_box() {
        const shapes = PlanShapes.bigPlan(setM)
        const empty = JSON.stringify({ width: setM, depth: setM, shapes: shapes })
        fake.plans = []
        fake.seen = []
        fake.step = 0
        fake.planJson = empty
        // The grab renders the whole window: the canvas of the other tests would be drawn too.
        canvas.visible = false
        const area = createTemporaryObject(areaComponent, tc)
        waitForRendering(area)
        grabImage(area)

        // Pass 1: where the box is at each step.
        mousePress(area, boxFrom, boxFrom, Qt.LeftButton, Qt.NoModifier)
        for (let i = 0; i < steps; ++i) {
            moveTo(area, i)
        }
        mouseRelease(area, boxTo, boxTo, Qt.LeftButton, Qt.NoModifier)
        verify(fake.seen.length >= steps / 2, "the drag reached the controller: " + fake.seen.length)

        // Pass 2: the same drag, timed, with the plan of each step handed back.
        fake.plans = fake.seen.map(b => boxPlan(shapes, b))
        fake.planJson = empty
        grabImage(area)
        mousePress(area, boxFrom, boxFrom, Qt.LeftButton, Qt.NoModifier)
        const times = measure(area, i => moveTo(area, i))
        mouseRelease(area, boxTo, boxTo, Qt.LeftButton, Qt.NoModifier)
        report("box", times)
    }
}
