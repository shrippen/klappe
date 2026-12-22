import QtQuick
import QtTest
import "../../qml"

// D-79: the shooting schedule's board: strips with and without a synopsis, the column of the
// scenes on no day in a window that is not wide, the mouse and the keys. The controller only
// records the edits; what they do is `tests/controller/schedule.qml`'s.
TestCase {
    id: tc
    name: "Drehplan"
    width: 1500
    height: 800
    when: windowShown
    visible: true

    TestTexts { id: de; language: "de" }

    // One controller for all: it outlives every view, so none reads it gone.
    ScheduleFake { id: fake }
    Component {
        id: viewComponent
        DrehplanView { texts: de; width: tc.width; height: tc.height }
    }

    function makeView(width) {
        fake.board = fake.example()
        fake.edits = []
        fake.picked = []
        fake.sceneId = ""
        const view = createTemporaryObject(viewComponent, tc, { controller: fake, width: width, tierWidth: width })
        verify(view)
        waitForRendering(view)
        return view
    }

    function strip(view, name) {
        const item = findChild(view, name)
        verify(item, name)
        return item
    }

    function edits() {
        return JSON.stringify(fake.edits)
    }

    // Drags the strip `from` to `dy` off the middle of `to`.
    function drag(view, from, to, dy) {
        const start = strip(view, from)
        const end = typeof to === "string" ? strip(view, to) : to
        const a = start.mapToItem(tc, 40, start.height / 2)
        const b = end.mapToItem(tc, 40, end.height / 2 + dy)
        mouseDrag(tc, a.x, a.y, b.x - a.x, b.y - a.y)
    }

    function test_a_synopsis_is_the_second_line() {
        const view = makeView(1500)
        const two = strip(view, "strip.s1")
        const one = strip(view, "strip.s2")

        compare(findChild(two, "second").text, "Die Wache schläft.")
        verify(findChild(two, "second").visible)
        verify(!findChild(one, "second").visible)
        verify(two.height > one.height, two.height + " " + one.height)
        compare(findChild(one, "setting").text, "INT")
        compare(findChild(one, "time").text, "TAG")
    }

    function test_a_window_that_is_not_wide_folds_the_column() {
        const view = makeView(900)
        const column = findChild(view, "openColumn")
        const grip = findChild(view, "openGrip")

        verify(!column.visible)
        verify(grip.visible)
        mouseClick(grip)
        tryCompare(column, "visible", true)
        verify(findChild(view, "dayRows").width > 0)
        mouseClick(grip)
        tryCompare(column, "visible", false)
    }

    function test_a_wide_window_shows_the_column() {
        const view = makeView(1500)

        verify(findChild(view, "openColumn").visible)
    }

    function test_drag_within_a_day() {
        const view = makeView(1500)

        drag(view, "strip.s2", "strip.s1", -8)

        compare(edits(), JSON.stringify([{ MoveStrip: { schedule: "a", day: "d1", from: 1, to_day: "d1", at: 0 } }]))
    }

    function test_drag_to_another_day() {
        const view = makeView(1500)

        drag(view, "strip.s1", "strip.s3", 8)

        compare(edits(), JSON.stringify([{ MoveStrip: { schedule: "a", day: "d1", from: 0, to_day: "d2", at: 1 } }]))
    }

    function test_drag_onto_a_day_and_off_it() {
        const view = makeView(1500)

        drag(view, "strip.s4", "strip.s3", -8)
        drag(view, "strip.s3", findChild(view, "openColumn"), 0)

        compare(edits(), JSON.stringify([
            { PlaceStrip: { schedule: "a", day: "d2", at: 0, strip: { kind: "scene", scene: "s4" } } },
            { RemoveStrip: { schedule: "a", day: "d2", at: 0 } }]))
    }

    function test_the_keys_move_the_focused_strip() {
        const view = makeView(1500)
        strip(view, "strip.s1").forceActiveFocus()

        keyClick(Qt.Key_Down, Qt.AltModifier)
        keyClick(Qt.Key_Delete)
        strip(view, "strip.s4").forceActiveFocus()
        keyClick(Qt.Key_Left, Qt.AltModifier)

        compare(fake.edits.length, 3, edits())
        compare(fake.edits[0].MoveStrip.at, 1)
        verify(fake.edits[1].RemoveStrip)
        compare(fake.edits[2].PlaceStrip.strip.scene, "s4")
    }

    function test_the_arrows_step_over_the_heads() {
        const view = makeView(1500)
        strip(view, "strip.s2").forceActiveFocus()

        keyClick(Qt.Key_Down)

        verify(strip(view, "strip.s3").activeFocus)
        compare(edits(), "[]")
    }

    function test_a_click_picks_the_scene() {
        const view = makeView(1500)

        mouseClick(strip(view, "strip.s2"))

        compare(fake.picked, ["s2"])
        compare(edits(), "[]")
    }

    function test_no_plan_offers_one() {
        const view = makeView(1500)
        fake.board = { versions: [], shown: null }
        fake.sessionRevision++

        verify(findChild(view, "noSchedule").visible)
        mouseClick(findChild(view, "addSchedule"))

        compare(fake.edits[0].AddSchedule.name, "Fassung 1")
    }
}
