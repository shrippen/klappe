import QtQuick
import QtQuick.Layouts
import QtTest
import QtCore
import "../../qml"

// Workspace columns (D-44, D-50), the plan's controls (D-48) and lock badges (D-50): the plan fills
// the work area edge to edge at every width, the script and shot columns float over it and fold to
// grips (below the wide step they start folded), their widths and folds are kept, and nothing is cut
// off by the window's edge. Pictures of the steps go to the temp folder (TMPDIR).
TestCase {
    id: tc
    name: "WorkspaceColumns"
    width: 1700
    height: 900
    when: windowShown
    visible: true

    readonly property real tolerance: 0.5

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

    // The settings need the names the app sets; the runner has none.
    function initTestCase() {
        Qt.application.organization = "klappe-test"
        Qt.application.domain = "klappe.test"
    }

    function make(w, h) {
        win = createTemporaryObject(windowComponent, tc, { width: w, height: h || 800 })
        verify(win)
        const work = win.workspace
        work.scriptWidth = work.paneDefault
        work.shotWidth = work.paneDefault
        // Wide keeps its columns open, the other steps start with grips (D-50).
        work.fold("script", work.tier !== Workspace.Tier.Wide)
        work.fold("shot", work.tier !== Workspace.Tier.Wide)
        work.shotView = "tiles"
        work.shotOrder = "cut"
        waitForRendering(work)
        return work
    }

    function part(work, name) {
        const item = findChild(work, name)
        verify(item, name)
        return item
    }

    // The part's box in the workspace; empty if it is not shown.
    function box(work, name) {
        const item = part(work, name)
        if (!item.visible) {
            return null
        }
        const at = item.mapToItem(work, 0, 0)
        return { name: name, x: at.x, y: at.y, w: item.width, h: item.height }
    }

    function inside(work, b) {
        verify(b.x >= -tolerance && b.y >= -tolerance, b.name + " starts outside")
        verify(b.x + b.w <= work.width + tolerance, b.name + " ends right of the window: " + (b.x + b.w))
        verify(b.y + b.h <= work.height + tolerance, b.name + " ends below the window: " + (b.y + b.h))
        verify(b.w > 0 && b.h > 0, b.name + " is empty")
    }

    function apart(a, b) {
        const overlap = a.x < b.x + b.w - tolerance && b.x < a.x + a.w - tolerance
                     && a.y < b.y + b.h - tolerance && b.y < a.y + a.h - tolerance
        verify(!overlap, a.name + " lies on " + b.name)
    }

    // The shown columns and grips are whole inside the work area; the columns lie on the plan
    // (that is the point of D-44) but not on each other.
    function columnsInside(work, step) {
        const boxes = ["scriptColumn", "shotColumn"].map(n => box(work, n)).filter(b => b !== null)
        boxes.forEach(b => inside(work, b))
        for (const g of ["scriptGrip", "shotGrip"]) {
            inside(work, box(work, g))
        }
        if (boxes.length === 2) {
            apart(boxes[0], boxes[1])
        }
    }

    // A plan to draw: without one the plan's controls stay hidden.
    function withPlan() {
        fake.planJson = JSON.stringify({ width: 10, depth: 8, shapes: [] })
    }

    function shoot(work, step) {
        const dir = StandardPaths.writableLocation(StandardPaths.TempLocation).toString().replace("file://", "")
        const image = grabImage(win)
        image.save(dir + "/klappe-workspace-" + step + ".png")
    }

    // The settings of a name nobody used: what a first start finds.
    property int fresh: 0
    function freshWindow(w) {
        fresh++
        Qt.application.organization = "klappe-test-fresh-" + Date.now() + "-" + fresh
        const work = createTemporaryObject(windowComponent, tc, { width: w, height: 800 })
        win = work
        waitForRendering(work.workspace)
        return work.workspace
    }

    function test_remembered_widths_are_cut_to_the_window() {
        const work = make(1400)
        work.fold("script", false)
        work.fold("shot", false)
        work.scriptWidth = work.paneMax
        work.shotWidth = work.paneMax
        waitForRendering(work)
        wait(50)

        columnsInside(work, "1400")
        const plan = part(work, "plan")
        const left = part(work, "scriptColumn")
        const right = part(work, "shotColumn")
        // The plan keeps `planMin` between the columns.
        verify(right.x - (left.x + left.width) >= work.planMin - tolerance, "gap " + (right.x - left.x - left.width))
        // What was remembered stays for a wider window.
        compare(work.scriptWidth, work.paneMax)
    }

    function test_the_view_menu_unfolds_a_folded_pane() {
        const work = make(1600)
        work.fold("script", true)
        compare(work.scriptShown, false)

        work.setArea("script", true)

        compare(work.scriptFolded, false)
        compare(work.scriptShown, true)
    }

    // D-44: the plan is the whole work area, whatever the width; the timeline stays below it.
    function test_the_plan_fills_the_work_area_at_every_width() {
        for (const w of [1700, 1440, 1280, 900]) {
            const work = make(w, 800)
            const plan = part(work, "plan")
            const line = part(work, "timeline")
            const at = plan.mapToItem(work, 0, 0)

            compare(at.x, 0, "x at " + w)
            compare(at.y, 0, "y at " + w)
            compare(plan.width, work.width, "width at " + w)
            // Down to the timeline, with the rule between them.
            const lineTop = line.mapToItem(work, 0, 0).y
            verify(Math.abs(at.y + plan.height - lineTop) <= 1 + tolerance, "plan ends at " + (at.y + plan.height) + ", timeline starts at " + lineTop)
            verify(work.height - (lineTop + line.height) <= tolerance, "timeline docked at the bottom, " + w)
        }
    }

    function test_wide_floats_the_columns_over_the_plan() {
        const work = make(1600)
        const plan = part(work, "plan")
        const planBox = box(work, "plan")

        const columns = ["scriptColumn", "shotColumn"].map(n => box(work, n))
        verify(columns.every(b => b !== null), "both columns are open")
        columnsInside(work, "wide")
        // They lie on the plan, which keeps its whole width.
        for (const b of columns) {
            verify(b.x >= planBox.x && b.x + b.w <= planBox.x + planBox.w)
            verify(b.y + b.h <= planBox.y + planBox.h)
        }
        compare(plan.width, work.width)
        // The script column sits at the left edge, the shot column at the right one.
        verify(columns[0].x < work.width / 4)
        verify(columns[1].x + columns[1].w > work.width * 3 / 4)
        shoot(work, "wide")
    }

    // D-44 and D-50: a click on a grip folds the column to it and opens it again; the plan does not move.
    function test_a_column_folds_to_its_grip_and_back() {
        const work = make(1600)
        const plan = part(work, "plan")
        const widthBefore = plan.width

        for (const [name, grip, column] of [["script", "scriptGrip", "scriptColumn"], ["shot", "shotGrip", "shotColumn"]]) {
            compare(part(work, column).visible, true)
            compare(part(work, grip).expanded, true)

            mouseClick(part(work, grip))

            compare(work.scriptShown, name === "shot", name + " folded")
            compare(part(work, column).visible, false)
            compare(part(work, grip).visible, true)
            compare(part(work, grip).expanded, false)
            compare(plan.width, widthBefore)
            shoot(work, "wide-folded-" + name)

            mouseClick(part(work, grip))

            compare(part(work, column).visible, true)
            compare(part(work, grip).expanded, true)
        }
        columnsInside(work, "reopened")
    }

    // D-50: below the wide step the columns start as grips; D-09's tabs are gone.
    function test_the_columns_start_folded_below_wide() {
        for (const [w, folded] of [[1700, false], [1400, false], [1280, true], [1000, true], [900, true], [720, true]]) {
            const work = freshWindow(w)

            compare(work.scriptFolded, folded, "script at " + w)
            compare(work.shotFolded, folded, "shot at " + w)
            compare(part(work, "scriptColumn").visible, !folded)
            compare(part(work, "shotColumn").visible, !folded)
            verify(part(work, "scriptGrip").visible && part(work, "shotGrip").visible, "grips at " + w)
            columnsInside(work, "fresh " + w)
        }
        Qt.application.organization = "klappe-test"
    }

    function test_a_folded_grip_has_symbol_name_and_the_edge() {
        const work = make(1280)
        const left = part(work, "scriptGrip")
        const right = part(work, "shotGrip")

        compare(left.edge, Qt.LeftEdge)
        compare(right.edge, Qt.RightEdge)
        compare(left.title, "Drehbuch")
        compare(right.title, "Shot")
        verify(String(left.iconSource) !== "" && String(right.iconSource) !== "")
        compare(box(work, "scriptGrip").x, 0)
        fuzzyCompare(box(work, "shotGrip").x + right.width, work.width, tolerance)
        shoot(work, "medium")
    }

    // The shot drawer stood about 88 px past the right edge at 1280 x 800 (drawer content x 1341 to
    // 1700): a Drawer places itself by the window, not by its parent. D-44 has no drawers; the shot
    // column opens inside the work area.
    function test_the_shot_column_stays_inside_the_window_at_1280() {
        const work = make(1280, 800)

        mouseClick(part(work, "shotGrip"))

        compare(work.shotShown, true)
        tryVerify(() => part(work, "shotColumn").visible)
        wait(300)
        const column = part(work, "shotColumn")
        const right = column.mapToItem(work, column.width, 0).x
        verify(right <= work.width + tolerance, "shot column ends at " + right + " of " + work.width)
        columnsInside(work, "1280")
        shoot(work, "medium-shot")
        work.setArea("shot", false)
    }

    function test_the_script_column_opens_from_its_grip_at_900() {
        const work = make(900, 800)

        mouseClick(part(work, "scriptGrip"))

        compare(work.scriptShown, true)
        tryVerify(() => part(work, "scriptColumn").visible)
        columnsInside(work, "900")
        // The plan keeps its room beside the column.
        const column = box(work, "scriptColumn")
        verify(work.width - (column.x + column.w) >= work.planMin - tolerance)
        compare(part(work, "plan").width, work.width)
        shoot(work, "narrow-script")
        work.setArea("script", false)
    }

    function test_the_view_toggles_follow_the_step() {
        const wide = make(1600)
        wide.setArea("script", false)
        compare(wide.scriptShown, false)
        compare(part(wide, "scriptColumn").visible, false)
        compare(part(wide, "scriptHandle").visible, false)
        compare(part(wide, "scriptGrip").visible, true)

        const narrow = make(800)
        narrow.setArea("shot", true)
        compare(narrow.shotShown, true)
        compare(part(narrow, "shotColumn").visible, true)
        narrow.setArea("shot", false)
        compare(narrow.shotShown, false)
    }

    // The folds are kept for the next window, one pair for the wide step and one for the others.
    function test_the_folds_stay_for_the_next_window_per_step() {
        const wide = freshWindow(1600)
        wide.fold("shot", true)
        wait(50)
        win.destroy()
        wait(50)

        // Same settings, a narrower window: its own pair, still at the first start's folds.
        const smallWindow = createTemporaryObject(windowComponent, tc, { width: 1000, height: 800 })
        const small = smallWindow.workspace
        compare(small.scriptFolded, true)
        compare(small.shotFolded, true)
        small.fold("script", false)
        wait(50)
        smallWindow.destroy()
        wait(50)

        const again = createTemporaryObject(windowComponent, tc, { width: 1000, height: 800 }).workspace
        compare(again.scriptFolded, false)
        compare(again.shotFolded, true)
        const back = createTemporaryObject(windowComponent, tc, { width: 1600, height: 800 }).workspace
        compare(back.shotFolded, true)
        compare(back.scriptFolded, false)
        Qt.application.organization = "klappe-test"
    }

    function test_a_handle_sets_the_width_and_keeps_the_plan() {
        const work = make(1600)
        const handle = part(work, "scriptHandle")

        handle.setValue(500)
        compare(work.scriptWidth, 500)

        handle.setValue(99999)
        verify(work.scriptWidth <= handle.to)
        waitForRendering(work)
        compare(part(work, "plan").width, work.width)
        columnsInside(work, "dragged")
        const left = box(work, "scriptColumn")
        const right = box(work, "shotColumn")
        verify(right.x - (left.x + left.w) >= work.planMin - tolerance)
    }

    function test_the_shot_handle_is_inverted() {
        const work = make(1600)
        const handle = part(work, "shotHandle")

        compare(handle.inverted, true)
        handle.setValue(420)
        compare(work.shotWidth, 420)
    }

    function test_a_double_click_folds_and_opens_the_pane() {
        const work = make(1600)
        const handle = part(work, "shotHandle")

        mouseDoubleClickSequence(handle, handle.width / 2, handle.height / 2)

        compare(work.shotFolded, true)
        compare(part(work, "shotColumn").visible, false)
        compare(part(work, "shotGrip").visible, true)
        columnsInside(work, "folded")
        shoot(work, "wide-folded")

        mouseClick(part(work, "shotGrip"))

        compare(work.shotFolded, false)
        compare(part(work, "shotColumn").visible, true)
    }

    function test_the_widths_stay_for_the_next_window() {
        const work = make(1600)
        work.scriptWidth = 444
        work.fold("shot", true)
        // The settings store on the next turn of the event loop; a destroyed window is gone after one.
        wait(50)
        win.destroy()
        wait(50)

        const next = createTemporaryObject(windowComponent, tc, { width: 1600, height: 800 }).workspace

        compare(next.scriptWidth, 444)
        compare(next.shotFolded, true)
    }

    // D-48: the scale bar at the bottom left and the zoom cluster at the bottom right, wired to the
    // plan; the columns stand clear of them.
    function test_the_scale_bar_and_the_zoom_cluster_work() {
        withPlan()
        for (const w of [1700, 1280]) {
            const work = make(w, 800)
            work.fold("script", false)
            work.fold("shot", false)
            waitForRendering(work)
            const canvas = part(work, "planCanvas")
            const bar = part(work, "scaleBar")
            const cluster = part(work, "zoomCluster")

            compare(bar.pixelsPerUnit, canvas.zoom)
            verify(bar.length > 0)
            const barAt = bar.mapToItem(work, 0, 0)
            const clusterAt = cluster.mapToItem(work, 0, 0)
            verify(barAt.x < clusterAt.x || barAt.y < clusterAt.y, "scale bar at the left of the cluster or above it")
            verify(clusterAt.x + cluster.width <= work.width + tolerance && clusterAt.x + cluster.width > work.width / 2, "cluster at the right")
            // Q3-02: the columns reach down to the timeline, the controls stand between them.
            for (const name of ["scriptColumn", "shotColumn"]) {
                const column = box(work, name)
                verify(!overlaps(boxOfItem(work, bar, "scale bar"), column), name + " lies on the scale bar")
                verify(!overlaps(boxOfItem(work, cluster, "cluster"), column), name + " lies on the zoom cluster")
            }

            const before = canvas.zoom
            mouseClick(part(work, "zoomInButton"))
            verify(canvas.zoom > before, "zoom in")
            compare(part(work, "zoomValue").text, Math.round(100 * canvas.zoom / part(work, "planControls").basePxPerM) + " %")
            mouseClick(part(work, "zoomOutButton"))
            fuzzyCompare(canvas.zoom, before, 1e-6)
            mouseClick(part(work, "zoomInButton"))
            mouseClick(part(work, "zoomValue"))
            fuzzyCompare(canvas.zoom, before, 1e-6)
            shoot(work, "controls-" + w)
        }
        fake.planJson = ""
    }

    function test_the_grid_toggle_hides_the_grid_and_snapping_goes_on() {
        withPlan()
        const work = make(1600)
        const canvas = part(work, "planCanvas")
        work.gridShown = true
        fake.calls = []
        verify(canvas.gridStep > 0)

        mouseClick(part(work, "gridToggle"))

        compare(work.gridShown, false)
        compare(canvas.gridStep, 0)
        mouseClick(part(work, "snapButton"))
        compare(fake.calls, [["snap", false]])
        part(work, "gridBox").currentIndex = 0
        part(work, "gridBox").activated(0)
        compare(fake.calls[1], ["grid", "cm50"])

        mouseClick(part(work, "gridToggle"))
        verify(canvas.gridStep > 0)
        fake.planJson = ""
    }

    // D-50: a locked layer shows a lock with its name at the plan's edge; a click opens the layers.
    function test_a_locked_layer_shows_a_badge_that_opens_the_layers() {
        withPlan()
        const work = make(1600)
        compare(findChild(work, "lockBadge_set"), null)

        fake.locksJson = JSON.stringify({ set: true })
        waitForRendering(work)
        const badge = part(work, "lockBadge_set")
        verify(badge.visible)
        compare(findChild(badge, "lockBadgeButton_set").text, "Set gesperrt")
        columnsInside(work, "locked")
        const at = badge.mapToItem(work, 0, 0)
        verify(at.y >= 0 && at.y < work.height / 4, "at the plan's top edge")
        const popover = part(work, "layersPopover")
        compare(popover.opened, false)

        mouseClick(findChild(badge, "lockBadgeButton_set"))

        tryCompare(popover, "opened", true)
        popover.close()
        fake.locksJson = JSON.stringify({ set: false })
        compare(findChild(work, "lockBadge_set"), null)
        fake.locksJson = ""
        fake.planJson = ""
    }

    // The layers button stays in view over the edge-to-edge plan: the shot column starts below it.
    function test_the_layers_button_is_not_covered_by_the_columns() {
        for (const w of [1700, 1280]) {
            const work = make(w)
            work.fold("script", false)
            work.fold("shot", false)
            waitForRendering(work)
            const button = part(work, "layersButton")
            const at = button.mapToItem(work, 0, 0)

            verify(at.x + button.width <= work.width + tolerance && at.y >= 0, "inside at " + w)
            apart({ name: "layersButton", x: at.x, y: at.y, w: button.width, h: button.height }, box(work, "shotColumn"))
            apart({ name: "layersButton", x: at.x, y: at.y, w: button.width, h: button.height }, box(work, "shotGrip"))
        }
    }

    // D-48: the measures switch goes to the controller, which draws the lengths; building locks it on.
    function test_the_measures_switch_tells_the_controller() {
        withPlan()
        const work = make(1600)
        work.mode = "stage"
        work.lengthsShown = false
        fake.calls = []
        const toggle = part(work, "lengthsToggle")
        verify(toggle.enabled && !toggle.checked)

        mouseClick(toggle)

        compare(work.lengthsShown, true)
        compare(fake.calls, [["lengths", true]])

        work.mode = "build"
        verify(!part(work, "lengthsToggle").enabled)
        verify(part(work, "lengthsToggle").checked)
        work.mode = "stage"
        work.lengthsShown = false
        fake.planJson = ""
    }

    // The box of `child` in the work area, for `apart`.
    function boxOfItem(work, item, name) {
        const at = item.mapToItem(work, 0, 0)
        return { name: name, x: at.x, y: at.y, w: item.width, h: item.height }
    }

    function overlaps(a, b) {
        return a.x < b.x + b.w - tolerance && b.x < a.x + a.w - tolerance
            && a.y < b.y + b.h - tolerance && b.y < a.y + a.h - tolerance
    }

    // LH-101, D-21: what stands at the plan's left edge (the hint line, the notice that the plan is
    // drawn on another set) is not covered by the open script column.
    function test_the_hint_and_the_notice_stand_clear_of_the_open_column() {
        fake.projectJson = JSON.stringify({
            scenes: [{ id: "s15", number: "15", heading: "EXT. HAFEN - TAG" }], places: [], plans: [{ id: "p1", name: "Plan A", shots: 0 }],
            plan: "p1", locations: [],
            elsewhere: { drawn_on: "hof", drawn_on_name: "Burghof", shot_at: "saal", shot_at_name: "Sängersaal" }
        })
        withPlan()
        for (const w of [1700, 1280, 900]) {
            const work = make(w, 800)
            work.tool = "wall"
            work.toolHint = "Klick setzt den Anfang der Wand. Das Werkzeug bleibt aktiv, Esc wählt die Auswahl."
            work.fold("script", false)
            waitForRendering(work)
            const column = box(work, "scriptColumn")
            const hint = part(work, "hintLine")
            const notice = part(work, "planElsewhere")

            verify(hint.visible && notice.visible, "shown at " + w)
            verify(!overlaps(boxOfItem(work, hint, "hint"), column), "hint lies on the script column at " + w)
            verify(!overlaps(boxOfItem(work, notice, "notice"), column), "notice lies on the script column at " + w)
            work.fold("script", true)
        }
        fake.projectJson = ""
        fake.planJson = ""
    }

    // The cards of the tools (length, note, measure) stand above the plan's controls.
    function test_the_tool_cards_stand_clear_of_the_zoom_cluster() {
        withPlan()
        for (const w of [1700, 1280, 900]) {
            const work = make(w, 800)
            work.tool = "note"
            fake.asksNote = true
            waitForRendering(work)
            const cluster = boxOfItem(work, part(work, "zoomCluster"), "cluster")
            const bar = boxOfItem(work, part(work, "scaleBar"), "scale bar")
            const card = part(work, "noteCard")

            verify(card.visible, "note card at " + w)
            const cardBox = boxOfItem(work, card, "note card")
            verify(!overlaps(cardBox, cluster), "note card lies on the zoom cluster at " + w)
            verify(!overlaps(cardBox, bar), "note card lies on the scale bar at " + w)
            fake.asksNote = false
        }
        fake.planJson = ""
    }

    readonly property var overlayTops: ["lockBadge_set", "lockBadge_figures", "planElsewhere"]

    // The window with `script` and `shot` asked open, one card of the tools asked, a hint shown.
    function overlayWindow(w, script, shot, card) {
        const work = make(w, 800)
        work.tool = "scale"
        work.toolHint = "Klick setzt den ersten Punkt. Das Werkzeug bleibt aktiv, Esc wählt die Auswahl."
        work.fold("script", !script)
        work.fold("shot", !shot)
        fake.scalePoints = card === "lengthCard" ? 2 : 0
        fake.asksNote = card === "noteCard"
        part(work, "plan").asksMeasure = card === "measureCard" ? "height" : ""
        waitForRendering(work)
        wait(50)
        return work
    }

    // Every overlay is shown, in the window, off the columns and grips (and, if at the bottom, off
    // the plan's controls), and none lies on another of its group (top stack, bottom).
    function checkOverlays(work, card, step) {
        const hold = ["scriptGrip", "shotGrip"].concat(work.scriptFolded ? [] : ["scriptColumn"]).concat(work.shotFolded ? [] : ["shotColumn"])
            .map(n => boxOfItem(work, part(work, n), n))
        const controls = [boxOfItem(work, part(work, "zoomCluster"), "cluster"), boxOfItem(work, part(work, "scaleBar"), "scale bar")]
        const plan = part(work, "plan")
        for (const c of controls) {
            verify(c.x >= plan.leftInset - tolerance && c.x + c.w <= work.width - plan.rightInset + tolerance, c.name + " leaves the free area at " + step)
        }
        const shown = overlayTops.concat(["hintLine", card]).map(n => boxOfItem(work, part(work, n), n))
        for (const b of shown) {
            const bottom = b.name.indexOf("Card") > 0 || b.name === "hintLine"
            verify(part(work, b.name).visible, b.name + " shown at " + step)
            for (const other of hold.concat(bottom ? controls : [])) {
                verify(!overlaps(b, other), b.name + " " + JSON.stringify(b) + " lies on " + other.name + " at " + step)
            }
            verify(b.x >= -tolerance && b.x + b.w <= work.width + tolerance, b.name + " leaves the window at " + step)
        }
        for (const group of [shown.slice(0, 3), shown.slice(3)]) {
            group.forEach((a, i) => group.slice(i + 1).forEach(b => verify(!overlaps(a, b), a.name + " lies on " + b.name + " at " + step)))
        }
    }

    // One rule for everything the plan places over itself: the hint, the notice, the cards of the
    // tools and the lock badges stand in the free area between the grips and open columns, so none
    // lies on a column, on the plan's controls or on another overlay, at every width.
    function test_every_overlay_stands_in_the_free_area() {
        fake.projectJson = JSON.stringify({
            scenes: [{ id: "s15", number: "15", heading: "EXT. HAFEN - TAG" }], places: [], plans: [{ id: "p1", name: "Plan A", shots: 0 }],
            plan: "p1", locations: [],
            elsewhere: { drawn_on: "hof", drawn_on_name: "Burghof", shot_at: "saal", shot_at_name: "Sängersaal" }
        })
        fake.locksJson = JSON.stringify({ set: true, figures: true })
        withPlan()
        const asked = [[true, true], [true, false], [false, true]]
        for (const w of [1700, 1280, 900, 720]) {
            for (const [script, shot] of asked) {
                for (const card of ["lengthCard", "noteCard", "measureCard"]) {
                    // What a width may not have both of open is folded (D-44): the columns shown are the state.
                    checkOverlays(overlayWindow(w, script, shot, card), card, w + " " + (script ? "script " : "") + (shot ? "shot " : "") + card)
                }
            }
        }
        fake.projectJson = ""
        fake.locksJson = ""
        fake.scalePoints = 0
        fake.asksNote = false
        fake.planJson = ""
    }

    // "One column when narrow": where both open columns would leave the plan less than `planMin`
    // between them, opening one folds the other; the grips, the View menu and the jump into the
    // script all go through `fold`. At 1700 both stay.
    function test_one_column_when_the_free_area_is_narrow() {
        for (const w of [720, 900, 1280, 1700]) {
            const work = make(w, 800)
            work.fold("script", true)
            work.fold("shot", true)
            const fits = work.width - 2 * work.gripWidth - 2 * work.paneMin >= work.planMin
            const step = String(w)

            mouseClick(part(work, "scriptGrip"))
            mouseClick(part(work, "shotGrip"))
            compare(work.shotFolded, false, "shot open at " + step)
            compare(work.scriptFolded, !fits, "script at " + step)
            if (fits) {
                const left = box(work, "scriptColumn")
                const right = box(work, "shotColumn")
                verify(right.x - (left.x + left.w) >= work.planMin - tolerance, "free width at " + step)
            }

            // The View menu and the jump into the script open it the same way.
            work.setArea("shot", false)
            work.setArea("script", true)
            work.setArea("shot", true)
            compare(work.scriptFolded, !fits, "menu at " + step)
            work.fold("shot", true)
            work.revealScript(1)
            compare(work.scriptFolded, false, "jump at " + step)
            compare(work.shotFolded, true)
            work.fold("shot", false)
            compare(work.scriptFolded, !fits)
        }
    }

    // The state stays what was chosen when a window is too narrow for it and wide again (within one
    // step: the steps keep their folds apart).
    function test_both_columns_come_back_when_the_window_widens() {
        const work = make(980, 800)
        work.fold("script", false)
        work.fold("shot", false)
        compare(work.scriptFolded, false)
        compare(work.shotFolded, false, "980: both fit")

        win.width = 900
        waitForRendering(work)
        compare(work.scriptFolded, false)
        compare(work.shotFolded, true, "narrow: one column")

        win.width = 980
        waitForRendering(work)
        compare(work.shotFolded, false, "wide again: both")
        work.fold("script", true)
        work.fold("shot", true)
    }

    // Folding a column never opens the other: with both left open and a window too narrow for it the
    // shot column only shows folded, and folding the script column leaves it folded.
    function test_folding_a_column_does_not_open_the_other() {
        const work = make(980, 800)
        work.fold("script", false)
        work.fold("shot", false)
        win.width = 800
        waitForRendering(work)
        compare(work.scriptFolded, false)
        compare(work.shotFolded, true, "narrow: the shot column is folded")

        mouseClick(part(work, "scriptGrip"))

        compare(work.scriptFolded, true)
        compare(work.shotFolded, true, "folding the script column opened the shot column")
        win.width = 980
        waitForRendering(work)
        compare(work.shotFolded, true, "and it stays folded when the window widens")
        work.fold("script", true)
        work.fold("shot", true)
    }

    // Opening a column that already shows open changes nothing: a jump into the script of a narrow
    // window leaves the shot column's stored choice, which comes back when the window widens.
    function test_opening_an_open_column_keeps_the_other_choice() {
        const work = make(980, 800)
        work.fold("script", false)
        work.fold("shot", false)
        win.width = 800
        waitForRendering(work)
        compare(work.shotFolded, true, "narrow: the shot column is folded")

        work.setArea("script", true)
        work.revealScript(1)

        win.width = 980
        waitForRendering(work)
        compare(work.scriptFolded, false)
        compare(work.shotFolded, false, "the shot column came back")
        work.fold("script", true)
        work.fold("shot", true)
    }

    // The lock badges and the notice that the plan is drawn on another set stand in one stack,
    // the badges above the notice; both answer a click, also with a column open.
    function test_the_badges_and_the_notice_are_both_clickable() {
        fake.projectJson = JSON.stringify({
            scenes: [{ id: "s15", number: "15", heading: "EXT. HAFEN - TAG" }], places: [], plans: [{ id: "p1", name: "Plan A", shots: 0 }],
            plan: "p1", locations: [],
            elsewhere: { drawn_on: "hof", drawn_on_name: "Burghof", shot_at: "saal", shot_at_name: "Sängersaal" }
        })
        fake.locksJson = JSON.stringify({ set: true, figures: true })
        withPlan()
        for (const w of [1280, 900, 720]) {
            const work = make(w, 800)
            work.fold("script", false)
            waitForRendering(work)
            fake.calls = []
            const popover = part(work, "layersPopover")
            const badge = boxOfItem(work, part(work, "lockBadge_figures"), "badge")
            const notice = boxOfItem(work, part(work, "planElsewhere"), "notice")
            verify(badge.y + badge.h <= notice.y + tolerance, "the badges stand above the notice at " + w)

            mouseClick(part(work, "newPlanThere"))
            compare(fake.calls, [["addPlan", ""]], "notice at " + w)

            mouseClick(part(work, "lockBadgeButton_figures"))
            tryCompare(popover, "opened", true, 5000, "badge at " + w)
            popover.close()
        }
        fake.projectJson = ""
        fake.locksJson = ""
        fake.planJson = ""
    }
}
