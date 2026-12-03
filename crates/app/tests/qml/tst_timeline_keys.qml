import QtQuick
import QtTest
import "../../qml"

// Timeline keys (LH-61, NF-06): a mark picked in the lanes moves with Left / Right by 0.1 s,
// with Shift by 1 s; a figure's mark is also selected in the plan, a camera's only here.
TestCase {
    id: tc
    name: "TimelineKeys"
    width: 900
    height: 700
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string tracksJson: "[]"
        function speechJson() { return "null" }
        property real time: 4
        property real duration: 20
        property string locksJson: "{}"
        property string selectedKey: ""
        property var seeks: []
        property var links: []
        property var nudges: []
        signal switched()
        signal looped(real toS)

        function seek(at) { seeks.push(at) }
        function stepMark(direction) {}
        function advance(dt, speed, looping) { return true }
        function setTrack(id, state) {}
        function selectShot(key) {}
        function dragTime(grab, seconds, snap) { return seconds }
        function dropTime(grab, seconds, snap) { return true }
        // As the bridge: the mark is selected in the plan.
        function showLink(kind, target, index) {
            links.push([kind, target, index])
            selectedKey = "mark:" + target + ":" + index
            return true
        }
        function nudgeTime(what, delta) {
            nudges.push([what, delta])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: timelineComponent
        Timeline {
            width: 900
            height: 700
            controller: fake
            allTracks: true
        }
    }

    // A figure row (marks at 4 and 8 s) and a camera row (marks at 0 and 4 s).
    readonly property string figureAndCamera: JSON.stringify([
        { kind: "figure", id: "anna", name: "Anna", label: "red", shown: true,
          segments: [], markers: [{ at_s: 4, text: "A 1" }, { at_s: 8, text: "A 2" }],
          lane: null, layer: "figures", selected: false },
        { kind: "camera", id: "a", name: "A", label: "green", shown: true,
          segments: [], markers: [{ at_s: 0, text: "A 1" }, { at_s: 4, text: "A 2" }],
          lane: null, layer: "cameras", selected: false }
    ])

    // A set object's row (LH-24): marks at 2 and 6 s.
    readonly property string objectRow: JSON.stringify([
        { kind: "object", id: "saeule", name: "Säule", label: "cyan", shown: true,
          segments: [], markers: [{ at_s: 2, text: "Säule 1" }, { at_s: 6, text: "Säule 2" }],
          lane: null, layer: "set", selected: false }
    ])

    function make(rows) {
        fake.tracksJson = rows || figureAndCamera
        fake.locksJson = "{}"
        fake.selectedKey = ""
        fake.time = 4
        fake.seeks = []
        fake.links = []
        fake.nudges = []
        const line = createTemporaryObject(timelineComponent, tc, { texts: de })
        verify(line)
        return line
    }

    function lanesOf(line) {
        return findChild(line, "tracks")
    }

    function rowY(lanes, row) {
        return lanes.rulerHeight + (row + 0.5) * lanes.trackHeight
    }

    function test_a_click_on_a_figure_mark_picks_and_selects_it() {
        const line = make()
        const lanes = lanesOf(line)

        mouseClick(lanes, lanes.xAt(8), rowY(lanes, 0))
        compare(fake.links, [["mark", "anna", 1]])
        compare(line.picked, { kind: "figure", id: "anna", index: 1 })
        compare(lanes.pickedMarker(), { track: 0, index: 1 })
    }

    function test_a_click_on_a_camera_mark_picks_it_without_a_selection() {
        const line = make()
        const lanes = lanesOf(line)

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        compare(fake.links, [])
        compare(line.picked, { kind: "camera", id: "a", index: 1 })
    }

    function test_arrows_move_the_picked_mark_a_tenth_and_with_shift_a_second() {
        const line = make()
        const lanes = lanesOf(line)

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        keyClick(Qt.Key_Right)
        keyClick(Qt.Key_Left, Qt.ShiftModifier)
        compare(fake.nudges, [["camera:1:a", 0.1], ["camera:1:a", -1]])
        // The arrows moved the mark, they did not seek.
        compare(fake.seeks.length, 1)
    }

    // LH-24: an object's mark is picked and moved like a camera's, named `object:index:id`.
    function test_an_object_mark_is_picked_and_moved() {
        const line = make(objectRow)
        const lanes = lanesOf(line)

        mouseClick(lanes, lanes.xAt(6), rowY(lanes, 0))
        compare(fake.links, [])
        compare(line.picked, { kind: "object", id: "saeule", index: 1 })
        keyClick(Qt.Key_Left)
        compare(fake.nudges, [["object:1:saeule", -0.1]])
    }

    function test_without_a_pick_the_arrows_seek() {
        const line = make()
        const lanes = lanesOf(line)

        lanes.forceActiveFocus()
        keyClick(Qt.Key_Right)
        compare(fake.nudges, [])
        compare(fake.seeks, [5])
    }

    function test_enter_picks_the_marks_under_the_playhead_in_turn() {
        const line = make()
        const lanes = lanesOf(line)

        lanes.forceActiveFocus()
        keyClick(Qt.Key_Return)
        compare(line.picked, { kind: "figure", id: "anna", index: 0 })
        keyClick(Qt.Key_Return)
        compare(line.picked, { kind: "camera", id: "a", index: 1 })
        keyClick(Qt.Key_Right)
        compare(fake.nudges, [["camera:1:a", 0.1]])
    }

    function test_escape_a_click_beside_or_another_selection_drops_the_pick() {
        const line = make()
        const lanes = lanesOf(line)

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        keyClick(Qt.Key_Escape)
        compare(line.picked, null)

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        mouseClick(lanes, lanes.xAt(12), rowY(lanes, 1))
        compare(line.picked, null)

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        fake.selectedKey = "figure:ben"
        compare(line.picked, null)
    }

    // A locked layer keeps its marks: the arrows seek as without a pick.
    function test_a_locked_layer_is_not_moved_by_the_keys() {
        const line = make()
        const lanes = lanesOf(line)
        fake.locksJson = JSON.stringify({ cameras: true })

        mouseClick(lanes, lanes.xAt(4), rowY(lanes, 1))
        keyClick(Qt.Key_Right)
        compare(fake.nudges, [])
    }
}
