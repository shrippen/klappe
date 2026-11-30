import QtQuick
import QtQuick.Layouts
import QtTest
import QtCore
import "../../qml"

// What the workspace places over the plan (D-44, D-50): the hint, the notice, the cards, the
// lock badges, and how the columns give way to each other when the window is narrow.
TestCase {
    id: tc
    name: "WorkspaceOverlays"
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
