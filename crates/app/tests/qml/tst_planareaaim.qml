import QtQuick
import QtTest
import "../../qml"

// PlanArea, gaze cross (D-64): Alt makes the cross a free point. What counts is Alt while the
// cross is dragged, not only at the press: the drop decides the gaze.
TestCase {
    id: tc
    name: "PlanAreaAim"
    width: 600
    height: 400
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property bool loaded: true
        property string planJson: ""
        property string selectedKey: ""
        property int selectedCount: 0
        property bool extendSelection: false
        property bool lassoSelection: false
        property bool freeAim: false
        property var drags: []

        function drag(fromX, fromY, x, y, done) {
            drags.push({ done: done, free: freeAim })
            return true
        }
        function place(x, y) { return true }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: areaComponent
        PlanArea {
            width: 600
            height: 400
            controller: fake
            texts: de
            tool: "select"
        }
    }

    function init() {
        fake.planJson = JSON.stringify({ width: 20, depth: 13, shapes: [] })
        fake.freeAim = false
        fake.drags = []
    }

    // Press with `atPress`, move twice, the second time and at the release with `atDrop`.
    function dragCross(area, atPress, atDrop) {
        mousePress(area, 100, 100, Qt.LeftButton, atPress)
        mouseMove(area, 140, 120, 0, Qt.LeftButton, atPress)
        mouseMove(area, 180, 140, 0, Qt.LeftButton, atDrop)
        mouseRelease(area, 180, 140, Qt.LeftButton, atDrop)
    }

    function lastDrop() {
        const drops = fake.drags.filter(d => d.done)
        return drops[drops.length - 1]
    }

    function test_alt_pressed_on_the_way_frees_the_aim() {
        const area = createTemporaryObject(areaComponent, tc)
        waitForRendering(area)

        dragCross(area, Qt.NoModifier, Qt.AltModifier)

        verify(lastDrop().free)
    }

    function test_alt_let_go_on_the_way_aims_at_an_element() {
        const area = createTemporaryObject(areaComponent, tc)
        waitForRendering(area)

        dragCross(area, Qt.AltModifier, Qt.NoModifier)

        verify(!lastDrop().free)
    }
}
