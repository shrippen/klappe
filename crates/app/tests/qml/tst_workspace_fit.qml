import QtQuick
import QtQuick.Layouts
import QtTest
import QtQuick.Controls as QQC2
import QtCore
import "../../qml"

// Q3-01, Q3-02 (planung/qa/RUNDE-3.md): the plan keeps its zoom and its centre when the work area
// changes size (the timeline's divider moves; a new track no longer does it, D-71), and the columns
// reach down to the timeline with the scale bar and the zoom cluster between them.
TestCase {
    id: tc
    name: "WorkspaceFit"
    width: 1700
    height: 900
    when: windowShown
    visible: true

    readonly property real tolerance: 0.5
    readonly property real detailsMin: 350

    WorkspaceFake { id: fake }

    readonly property var shotRow: ({
        follows: "", id: "s12-3", number: "12.3", camera: "a", camera_label: "A", size: "medium",
        angle: "eye-level", movement: "static", lens_mm: 50, own_lens_mm: null,
        description: "", props: "", gear: "", crew: "", note: "", axis_jump: false, axis_against: ""
    })

    readonly property var lampTrack: ({
        kind: "light", id: "lamp", name: "Lampe", label: "", shown: true, markers: [], segments: []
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

    function initTestCase() {
        Qt.application.organization = "klappe-test"
        Qt.application.domain = "klappe.test"
    }

    function make(w, h, shot) {
        const win = createTemporaryObject(windowComponent, tc, { width: w, height: h, shot: shot ? tc.shotRow : null })
        verify(win)
        const work = win.workspace
        work.scriptWidth = work.paneDefault
        work.shotWidth = work.paneDefault
        work.fold("script", true)
        work.fold("shot", !shot)
        work.shotView = "tiles"
        work.shotOrder = "cut"
        work.allTracks = false
        if (shot) {
            fake.shotPicked(tc.shotRow.id)
        }
        work.timelineHeight = work.timelineDefault
        work.timelineFolded = false
        waitForRendering(work)
        // The plan's layout settles after it opens (PlanFit.settleMs).
        wait(250)
        return work
    }

    function part(work, name) {
        const item = findChild(work, name)
        verify(item, name)
        return item
    }

    function boxOf(work, name) {
        const item = part(work, name)
        const at = item.mapToItem(work, 0, 0)
        return { name: name, x: at.x, y: at.y, w: item.width, h: item.height }
    }

    function withPlan() {
        fake.planJson = JSON.stringify({ width: 10, depth: 8, shapes: [] })
    }

    // The model point in the middle of the canvas.
    function centre(canvas) {
        return canvas.mapToModel(canvas.width / 2, canvas.height / 2)
    }

    // Q3-01: the divider makes the timeline taller, the plan area gets shorter; a new track
    // (a lamp is selected) changes nothing, the timeline's height is the window's (D-71).
    function test_a_new_timeline_track_keeps_zoom_and_centre() {
        withPlan()
        const work = make(1280, 800, false)
        work.allTracks = true
        waitForRendering(work)
        const canvas = part(work, "planCanvas")
        const height = canvas.height
        const zoom = canvas.zoom
        const at = centre(canvas)

        const before = work.timelineApplied
        fake.tracksJson = JSON.stringify(JSON.parse(fake.tracksJson).concat([lampTrack]))
        wait(100)
        compare(canvas.height, height)
        compare(work.timelineApplied, before)

        work.timelineHeight = before + 2 * work.gripWidth
        tryVerify(() => canvas.height < height, 2000, "the plan area did not get shorter")
        wait(50)

        fuzzyCompare(canvas.zoom, zoom, 1e-6)
        fuzzyCompare(centre(canvas).x, at.x, 1e-3)
        fuzzyCompare(centre(canvas).y, at.y, 1e-3)

        work.timelineHeight = before
        tryVerify(() => canvas.height === height)
        fuzzyCompare(canvas.zoom, zoom, 1e-6)
        fuzzyCompare(centre(canvas).x, at.x, 1e-3)
        fuzzyCompare(centre(canvas).y, at.y, 1e-3)
        fake.planJson = ""
    }

    // The plan fits when a plan opens and on "Plan einpassen", not on a later resize.
    function test_the_plan_fits_on_open_and_on_request() {
        withPlan()
        const work = make(1280, 800, false)
        work.allTracks = true
        waitForRendering(work)
        const canvas = part(work, "planCanvas")
        const fitted = canvas.zoom

        work.zoomPlan("in")
        const zoomed = canvas.zoom
        verify(zoomed > fitted)
        work.timelineHeight = work.timelineApplied + 2 * work.gripWidth
        wait(100)
        fuzzyCompare(canvas.zoom, zoomed, 1e-6)

        work.zoomPlan("fit")
        verify(canvas.zoom !== zoomed)
        fuzzyCompare(centre(canvas).x, 5, 1e-3)
        fuzzyCompare(centre(canvas).y, 4, 1e-3)

        // Another scene's plan opens: fitted again.
        work.zoomPlan("in")
        fake.planJson = JSON.stringify({ width: 20, depth: 12, shapes: [] })
        fake.sceneId = "s2"
        tryVerify(() => Math.abs(centre(canvas).x - 10) < 1e-3, 2000, "not fitted to the new plan")
        fuzzyCompare(centre(canvas).y, 6, 1e-3)
        fake.sceneId = ""
        fake.tracksJson = JSON.stringify(JSON.parse(fake.tracksJson).filter(t => t.kind !== "light"))
        fake.planJson = ""
    }

    // Q3-02: both columns reach down to the timeline.
    function test_the_columns_reach_down_to_the_timeline() {
        withPlan()
        const work = make(1700, 800, true)
        work.fold("script", false)
        waitForRendering(work)
        wait(50)
        const timeline = boxOf(work, "timeline")
        for (const name of ["scriptColumn", "shotColumn"]) {
            const b = boxOf(work, name)
            verify(Math.abs(b.y + b.h - timeline.y) <= work.height * 0.02 + 4, name + " ends at " + (b.y + b.h) + ", the timeline starts at " + timeline.y)
        }
        fake.planJson = ""
    }

    // Q3-02: the details form has room at 1280 x 800.
    function test_the_shot_details_have_room_at_1280() {
        const work = make(1280, 800, true)
        const card = part(work, "shotDetailsCard")
        verify(card.height >= detailsMin, "details are " + card.height + " px high")
    }

    // Q3-02: the scale bar and the zoom cluster lie in the free area between the open columns.
    function test_the_controls_lie_in_the_free_area() {
        withPlan()
        for (const w of [1700, 1280, 900, 720]) {
            const work = make(w, 800, true)
            work.fold("script", false)
            waitForRendering(work)
            wait(50)
            const plan = part(work, "plan")
            const left = plan.leftInset
            const right = work.width - plan.rightInset
            for (const name of ["zoomCluster", "scaleBar"]) {
                const b = boxOf(work, name)
                verify(part(work, name).visible, name + " is hidden at " + w)
                verify(b.x >= left - tolerance && b.x + b.w <= right + tolerance,
                       name + " " + b.x + ".." + (b.x + b.w) + " leaves the free area " + left + ".." + right + " at " + w)
            }
            const zoom = boxOf(work, "zoomValue")
            verify(zoom.x + zoom.w <= right + tolerance, "the percent button leaves the free area at " + w)
        }
        fake.planJson = ""
    }

    // Q3-02: the form is taller than the card: its scroll bar shows, PageDown and End scroll it.
    function test_the_details_scroll_bar_shows_and_keys_scroll() {
        const work = make(1280, 800, true)
        const details = part(work, "shotDetails")
        const flick = details.contentItem
        verify(flick.contentHeight > flick.height, "the form fits, nothing to scroll")

        const bar = details.QQC2.ScrollBar.vertical
        verify(bar.visible && bar.size < 1, "the scroll bar is not shown")

        part(work, "numberField").forceActiveFocus()
        compare(flick.contentY, 0)
        keyClick(Qt.Key_PageDown)
        verify(flick.contentY > 0, "PageDown did not scroll")
        // A text field keeps End for its cursor; focus on the form itself scrolls.
        flick.forceActiveFocus()
        keyClick(Qt.Key_End)
        fuzzyCompare(flick.contentY, flick.contentHeight - flick.height, 1)
        keyClick(Qt.Key_PageUp)
        verify(flick.contentY < flick.contentHeight - flick.height)
    }

    // Q3-02: the description is in view in the details without scrolling, in a window the height of
    // the real one (the header and the tool bar take about 150 px of 800).
    function test_the_description_is_in_view_without_scrolling() {
        const work = make(1280, 650, true)
        const details = part(work, "shotDetails")
        const field = part(work, "descriptionField")
        const flick = details.contentItem
        compare(flick.contentY, 0)

        const top = field.mapToItem(details, 0, 0).y
        verify(top >= 0 && top + field.height <= details.height,
               "description at " + top + ".." + (top + field.height) + " of " + details.height + " px")
    }

    // A zoom by hand within the settle moments after a plan opens ends them: the next resize keeps it.
    function test_a_zoom_by_hand_while_settling_is_kept() {
        withPlan()
        const work = make(1280, 800, false)
        work.allTracks = true
        const canvas = part(work, "planCanvas")

        fake.sceneId = "s9"
        wait(50)
        work.zoomPlan("in")
        const zoomed = canvas.zoom
        const height = canvas.height

        work.timelineHeight = work.timelineApplied + 2 * work.gripWidth
        tryVerify(() => canvas.height < height, 2000, "the plan area did not get shorter")
        wait(50)

        fuzzyCompare(canvas.zoom, zoomed, 1e-6)
        fake.sceneId = ""
        fake.planJson = ""
    }
}
