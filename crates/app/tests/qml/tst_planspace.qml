import QtQuick
import QtQuick.Layouts
import QtTest
import QtCore
import "../../qml"

// D-71, the plan's room: the timeline has a height of its own (a divider sets it, a double click
// folds it, its tracks scroll inside), the fields of a shot stand in the shot column in place of
// the list, and the focus key leaves the plan alone in the window.
TestCase {
    id: tc
    name: "PlanSpace"
    width: 1700
    height: 900
    when: windowShown
    visible: true

    readonly property real tolerance: 1

    WorkspaceFake { id: fake }

    readonly property var shotRow: ({
        follows: "", id: "s12-3", number: "12.3", camera: "a", camera_label: "A", size: "medium",
        angle: "eye-level", movement: "static", lens_mm: 50, own_lens_mm: null,
        description: "", props: "", gear: "", crew: "", note: "", axis_jump: false, axis_against: ""
    })

    TestTexts { id: de; language: "de" }

    Component {
        id: windowComponent
        WorkspaceWindow {
            texts: de
            controller: fake
            shot: tc.shotRow
        }
    }

    property var win: null
    // The fake's tracks as it starts, which the tests that add some start from again.
    property string tracksOne: ""

    // The settings need the names the app sets; the runner has none.
    function initTestCase() {
        Qt.application.organization = "klappe-test"
        Qt.application.domain = "klappe.test"
        tracksOne = fake.tracksJson
    }

    function init() {
        fake.tracksJson = tracksOne
    }

    function make(w, h, withShot) {
        win = createTemporaryObject(windowComponent, tc, { width: w, height: h, shot: withShot === false ? null : tc.shotRow })
        verify(win)
        const work = win.workspace
        work.scriptWidth = work.paneDefault
        work.shotWidth = work.paneDefault
        work.fold("script", false)
        work.fold("shot", false)
        work.shotView = "table"
        work.allTracks = false
        work.timelineHeight = work.timelineDefault
        work.timelineFolded = false
        work.focused = false
        if (withShot !== false) {
            fake.shotPicked(tc.shotRow.id)
        }
        waitForRendering(work)
        return work
    }

    function part(work, name) {
        const item = findChild(work, name)
        verify(item, name)
        return item
    }

    function box(work, name) {
        const item = part(work, name)
        const at = item.mapToItem(work, 0, 0)
        return { x: at.x, y: at.y, w: item.width, h: item.height }
    }

    // The cut row and `n` more rows (cameras), as the timeline's tracks.
    function manyTracks(n) {
        const tracks = JSON.parse(tracksOne).filter(t => t.kind === "cut")
        for (let i = 0; i < n; i++) {
            tracks.push({ kind: "camera", id: "c" + i, name: "C" + i, label: "", shown: true, markers: [], segments: [] })
        }
        return JSON.stringify(tracks)
    }

    // Z: the height is the window's; more tracks fill the list, which scrolls.
    function test_the_timeline_keeps_its_height_when_tracks_are_added() {
        const work = make(1400, 900)
        const line = part(work, "timeline")
        const scroll = part(work, "tracksScroll")
        const height = line.height

        compare(height, work.timelineDefault)
        tryVerify(() => !scroll.scrollable, 2000, "one row needs no scroll bar")

        work.allTracks = true
        fake.tracksJson = manyTracks(12)
        wait(100)
        compare(line.height, height)
        tryVerify(() => scroll.scrollable, 2000, "twelve rows scroll")
        compare(part(work, "tracks").implicitHeight > scroll.height, true)
    }

    // Z: the bar stays where it is while the rows scroll under it.
    function test_the_transport_bar_stays_when_the_rows_scroll() {
        const work = make(1400, 900)
        const bar = part(work, "transport")
        work.allTracks = true
        fake.tracksJson = manyTracks(12)
        const scroll = part(work, "tracksScroll")
        tryVerify(() => scroll.scrollable)
        const top = bar.mapToItem(work, 0, 0).y
        const rows = part(work, "tracks")
        const rowsTop = rows.mapToItem(work, 0, 0).y

        scroll.scrollTo(scroll.maxY, true)

        compare(bar.mapToItem(work, 0, 0).y, top)
        verify(rows.mapToItem(work, 0, 0).y < rowsTop, "the rows moved up")
    }

    // Z: a drag on the divider sets the height, the plan gets the rest; the settings keep it.
    function test_dragging_the_divider_changes_and_keeps_the_height() {
        const work = make(1400, 900)
        const handle = part(work, "timelineHandle")
        const line = part(work, "timeline")
        const was = line.height

        // A drag in steps, as a hand makes it: the handler starts after its threshold.
        mousePress(handle, handle.width / 2, handle.height / 2)
        for (let dy = 10; dy <= 60; dy += 10) {
            mouseMove(handle, handle.width / 2, handle.height / 2 - dy)
        }
        mouseRelease(handle, handle.width / 2, handle.height / 2 - 60)

        compare(work.timelineHeight, was + 60)
        tryCompare(line, "height", was + 60)
        const plan = box(work, "plan")
        verify(Math.abs(plan.y + plan.h - line.mapToItem(work, 0, 0).y) <= work.timelineHeight, "the plan fills the rest")

        wait(50)
        win.destroy()
        wait(50)
        const next = createTemporaryObject(windowComponent, tc, { width: 1400, height: 900 }).workspace
        compare(next.timelineHeight, was + 60)
    }

    // Z: the divider keeps the timeline between a bar with one row and what leaves the plan its room.
    function test_the_divider_has_limits() {
        const work = make(1400, 900)
        const line = part(work, "timeline")

        work.timelineHeight = 100000
        tryVerify(() => line.height > work.timelineDefault, 2000, "the timeline did not grow")
        verify(work.height - line.height >= work.planHeightMin - tolerance, "the plan has " + (work.height - line.height))

        work.timelineHeight = 1
        tryCompare(line, "height", line.rowsMin)
    }

    // Z: a double click folds the timeline to its bar and opens it to the height it had.
    function test_a_double_click_folds_the_timeline_to_its_bar() {
        const work = make(1400, 900)
        const handle = part(work, "timelineHandle")
        const line = part(work, "timeline")
        const was = line.height

        mouseDoubleClickSequence(handle, handle.width / 2, handle.height / 2)

        compare(work.timelineFolded, true)
        tryCompare(line, "height", line.headHeight)
        compare(part(work, "tracksScroll").visible, false)
        verify(part(work, "transport").visible)
        compare(handle.visible, true)

        mouseDoubleClickSequence(handle, handle.width / 2, handle.height / 2)

        compare(work.timelineFolded, false)
        tryCompare(line, "height", was)
        verify(part(work, "tracksScroll").visible)
    }

    // The visible plan: the strip between the open columns, measured from their boxes.
    function freeOf(work) {
        const left = work.scriptShown ? box(work, "scriptColumn") : null
        const right = work.shotShown ? box(work, "shotColumn") : null
        const from = left ? left.x + left.w : part(work, "scriptGrip").width
        const to = right ? right.x : work.width - part(work, "shotGrip").width
        return to - from
    }

    // S (owner, 06.12.): a selected shot shows its fields in the shot column, in place of the list.
    function test_a_selected_shot_shows_its_fields_in_the_shot_column() {
        const work = make(1700, 900)
        const column = box(work, "shotColumn")
        const fields = box(work, "shotDetails")

        verify(part(work, "shotDetails").visible)
        verify(!part(work, "shotTable").visible, "the list is hidden")
        verify(fields.x >= column.x - tolerance && fields.x + fields.w <= column.x + column.w + tolerance)
        verify(fields.y + fields.h <= column.y + column.h + tolerance)
        compare(findChild(work, "fieldsColumn"), null)
    }

    // S: "Zur Liste" brings the list back at the column's full height; none selected shows it too.
    function test_back_shows_the_list_at_the_full_height_of_the_column() {
        const work = make(1700, 900)
        const column = part(work, "shotColumn")
        const table = part(work, "shotTable")

        part(work, "backToList").clicked()

        verify(table.visible)
        verify(!part(work, "shotDetails").visible)
        tryVerify(() => table.mapToItem(column, 0, table.height).y > column.height - 2, 2000, "the table reaches the column's bottom")
        verify(table.height > column.height / 2)

        win.shot = null
        verify(table.visible)
    }

    // S: with the shot column folded there is nothing to show.
    function test_a_folded_shot_column_shows_no_fields() {
        const work = make(1700, 900)

        work.fold("shot", true)

        verify(!part(work, "shotColumn").visible)
    }

    // D-44, D-71: a selection never changes the plan's visible width or folds a column.
    function test_a_selection_leaves_the_plan_as_it_is() {
        for (const w of [1000, 1280, 1440]) {
            const work = make(w, 900)
            win.shot = null
            waitForRendering(work)
            const before = freeOf(work)
            const open = [work.scriptShown, work.shotShown]

            win.shot = tc.shotRow
            waitForRendering(work)

            compare(freeOf(work), before, "the plan's width at " + w)
            compare([work.scriptShown, work.shotShown], open, "the columns at " + w)
            verify(before >= work.planMin - tolerance, "the plan has " + before + " at " + w)
        }
    }

    // K: the focus key hides the columns, the grips and the timeline; the plan has the window.
    function test_the_focus_key_hides_the_three_areas_and_shows_them_again() {
        const work = make(1700, 900)
        const plan = part(work, "plan")
        const names = ["scriptColumn", "scriptGrip", "shotColumn", "shotGrip", "timeline", "timelineHandle"]
        const shown = names.map(n => part(work, n).visible)
        verify(shown.every(v => v), "all shown first: " + shown)
        const planHeight = plan.height

        work.focused = true
        waitForRendering(work)

        compare(work.focused, true)
        for (const n of names) {
            verify(!part(work, n).visible, n + " is still shown")
        }
        compare(plan.leftInset, 0)
        compare(plan.rightInset, 0)
        compare(plan.width, work.width)
        compare(plan.height, work.height)
        verify(plan.height > planHeight)
        // The folds are not touched: they are what comes back.
        compare(work.scriptFolded, false)
        compare(work.shotFolded, false)

        work.focused = false
        waitForRendering(work)

        compare(work.focused, false)
        for (const n of names) {
            verify(part(work, n).visible, n + " did not come back")
        }
        compare(plan.height, planHeight)
    }

    // K: a column folded before the focus stays folded after it.
    function test_the_focus_returns_a_folded_column_as_it_was() {
        const work = make(1700, 900)
        work.fold("script", true)

        work.focused = true
        work.focused = false

        verify(!part(work, "scriptColumn").visible)
        verify(part(work, "shotColumn").visible)
    }

    // K: a request to show a column ends the focus, and the column shows.
    function test_revealing_the_script_ends_the_focus() {
        const work = make(1700, 900)
        work.fold("script", true)
        work.focused = true

        work.revealScript(-1)

        compare(work.focused, false)
        verify(part(work, "scriptColumn").visible)
    }

    // K: while focused the View menu shows the columns as off; its toggle shows one and ends the focus.
    function test_the_view_menu_ends_the_focus() {
        const work = make(1700, 900)
        work.focused = true
        compare(work.scriptShown, false)
        compare(work.shotShown, false)

        work.setArea("shot", true)

        compare(work.focused, false)
        verify(part(work, "shotColumn").visible)
        verify(part(work, "scriptColumn").visible, "the other column is as it was")
    }

    // K: in focus the View menu shows the timeline as off; its toggle ends the focus and shows it.
    function test_the_view_menu_timeline_ends_the_focus() {
        const work = make(1700, 900)
        const asked = []
        work.timelineToggled.connect(on => asked.push(on))
        work.focused = true
        compare(work.timelineOn, false)

        work.setArea("timeline", true)

        compare(work.focused, false)
        compare(asked, [true])
    }
}
