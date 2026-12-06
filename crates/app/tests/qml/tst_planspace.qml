import QtQuick
import QtQuick.Layouts
import QtTest
import QtCore
import "../../qml"

// D-71, the plan's room: the timeline has a height of its own (a divider sets it, a double click
// folds it, its tracks scroll inside), the fields of the selected shot are a column left of the
// shot panel, and the focus key leaves the plan alone in the window.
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

    // S: the fields stand beside the shot column while a shot is selected, and only then.
    function test_the_fields_column_shows_only_with_a_selected_shot() {
        const work = make(1700, 900)
        const column = part(work, "fieldsColumn")
        const shot = box(work, "shotColumn")
        const plan = part(work, "plan")

        verify(column.visible)
        const fields = box(work, "fieldsColumn")
        verify(fields.x + fields.w <= shot.x + tolerance, "the fields end at " + (fields.x + fields.w) + ", the shot column starts at " + shot.x)
        compare(fields.y, shot.y)
        compare(fields.h, shot.h)
        const withFields = plan.rightInset
        verify(work.width - withFields <= fields.x + tolerance, "the plan leaves the fields' room")

        win.shot = null
        verify(!column.visible)
        verify(plan.rightInset < withFields, "no shot, the plan gets the room")
        compare(plan.rightInset, part(work, "shotGrip").width + work.shotApplied)

        win.shot = tc.shotRow
        verify(column.visible)
        compare(plan.rightInset, withFields)
    }

    // S: with the shot column folded there are no fields either.
    function test_a_folded_shot_column_takes_the_fields_with_it() {
        const work = make(1700, 900)

        work.fold("shot", true)

        verify(!part(work, "fieldsColumn").visible)
    }

    // S: the list has the whole height of the shot column, selected shot or not.
    function test_the_table_has_the_height_of_the_shot_column() {
        const work = make(1700, 900)
        const table = part(work, "shotTable")
        const column = part(work, "shotColumn")

        for (const shot of [tc.shotRow, null]) {
            win.shot = shot
            waitForRendering(work)
            const bottom = table.mapToItem(column, 0, table.height).y
            fuzzyCompare(bottom, column.height, 2 * tolerance, "the table ends at " + bottom + " of " + column.height)
            verify(table.height > column.height / 2)
        }
    }

    // K: the focus key hides the columns, the grips and the timeline; the plan has the window.
    function test_the_focus_key_hides_the_three_areas_and_shows_them_again() {
        const work = make(1700, 900)
        const plan = part(work, "plan")
        const names = ["scriptColumn", "scriptGrip", "shotColumn", "shotGrip", "fieldsColumn", "timeline", "timelineHandle"]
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

    // The room of the plan (D-44, D-71): a selection never folds a column; the fields column
    // floats over the plan's edge where the plan would fall under `planMin`.
    function freeOf(work) {
        const plan = part(work, "plan")
        return work.width - plan.leftInset - plan.rightInset
    }

    function test_a_selected_shot_folds_no_column() {
        for (const w of [1000, 1150]) {
            const work = make(w, 900)
            compare(work.scriptShown, true, "script at " + w)
            compare(work.shotShown, true, "shot at " + w)

            win.shot = null
            win.shot = tc.shotRow

            compare(work.scriptShown, true, "script after the selection at " + w)
            compare(work.shotShown, true)
            verify(part(work, "fieldsColumn").visible, "fields at " + w)
            verify(freeOf(work) >= work.planMin - tolerance, "the plan has " + freeOf(work) + " at " + w)
        }
    }

    function test_the_shot_column_alone_leaves_the_plan_its_room() {
        const work = make(800, 900)
        work.fold("script", true)

        verify(work.shotShown)
        verify(part(work, "fieldsColumn").visible)
        verify(freeOf(work) >= work.planMin - tolerance, "the plan has " + freeOf(work))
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
