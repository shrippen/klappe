import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtTest
import QtCore
import "../../qml"

// Workspace (D-44, D-09): the plan fills the work area edge to edge at every width, the script and
// shot columns float over it and fold to grips (below the wide step they start folded), their
// widths are kept, and nothing is cut off by the window's edge, the tool bar included (its
// options go into a popover below the wide step). Each step also leaves a picture in the temp
// folder (TMPDIR) to look at; the test checks the geometry, not the pixels.
TestCase {
    id: tc
    name: "Workspace"
    width: 1700
    height: 900
    when: windowShown
    visible: true

    readonly property real tolerance: 0.5

    QtObject {
        id: fake
        property bool loaded: true
        property string planJson: ""
        property string selectedKey: ""
        property int selectedCount: 0
        property bool extendSelection: false
        property bool lassoSelection: false
        property bool asksNote: false
        property string noteText: ""
        property bool measuring: false
        property int scalePoints: 0
        property int areaPoints: 0
        property bool snappingOn: true
        property string gridName: "m1"
        property string choicesJson: JSON.stringify({
            grid: [{ id: "cm50", step_m: 0.5 }, { id: "m1", step_m: 1 }],
            figure: [{ id: "elisabeth", name: "Elisabeth" }],
            object: [{ kind: "table", label: "", width_m: 1.6, depth_m: 0.9, shape: "rect", custom: false }],
            light: ["fresnel-650"],
            color: ["red", "orange", "yellow", "green", "cyan", "blue", "purple"],
            dash: ["solid", "dashed", "dotted"],
            fill: ["outline", "filled"],
            layer: ["set", "figures", "cameras", "lights", "notes"]
        })
        property string layersJson: ""
        property string projectJson: ""
        property string sceneId: ""
        property string scriptText: ""
        property string locksJson: ""
        property string scriptJson: JSON.stringify([
            { kind: "scene", text: "INNEN. BURGHOF – TAG", current: false, chips: [] },
            { kind: "action", text: "Elisabeth steigt die Treppe hinab.", current: true,
              chips: [{ text: "12.1", kind: "shot", target: "s12-1", index: 0, label: "", at_s: 0 }] },
            { kind: "character", text: "ELISABETH", current: false, chips: [] },
            { kind: "dialogue", text: "Wer hat die Tür offen gelassen?", current: false, chips: [] }
        ])
        property string tracksJson: JSON.stringify([
            { kind: "cut", id: "cut", name: "Cut", label: "", shown: true, markers: [],
              segments: [{ from_s: 0, to_s: 12, text: "12.1", selected: true, key: "s12-1" },
                         { from_s: 12, to_s: 20, text: "12.2", selected: false, key: "s12-2" }] },
            { kind: "camera", id: "a", name: "A", label: "", shown: true, markers: [], segments: [] },
            { kind: "figure", id: "elisabeth", name: "Elisabeth", label: "red", shown: true, markers: [], segments: [] }
        ])
        property real time: 6
        property real duration: 20
        property var calls: []
        signal switched()
        signal looped(real toS)

        function markInfo() { return "{}" }
        function setTool() { return true }
        function clearSelection() {}
        function setDrawStyle() { return true }
        function setSnapping(on) { calls.push(["snap", on]) }
        function setGrid(name) { calls.push(["grid", name]) }
        function selectShot(id) { calls.push(["shot", id]) }
        function showLink(kind, target, index) { calls.push(["link", kind, target, index]); return true }
        function seek(at) { calls.push(["seek", at]) }
        function advance() { return false }
        function stepMark() {}
        function setTrack() {}
        function setLayer() {}
        function setLock() {}
        function editShot() { return true }
        function setupChoices() { return "[]" }
        function setFollow() { return true }
        function addShot() { return true }
        function copyShot() { return true }
        function deleteShot() { return true }
    }

    readonly property var shotRow: ({
        follows: "", id: "s12-3", number: "12.3", camera: "a", camera_label: "A", size: "medium",
        angle: "eye-level", movement: "static", lens_mm: 50, own_lens_mm: null,
        description: "", props: "", gear: "", crew: "", note: "", axis_jump: false, axis_against: ""
    })

    TestTexts { id: de; language: "de" }

    // The window below the header, as Main builds it: tool bar, then the work area.
    Component {
        id: windowComponent
        ColumnLayout {
            property alias bar: bar
            property alias workspace: work
            // What stands left of the work area, as the module bar does (D-11).
            property real lead: 0
            spacing: 0

            PlanTools {
                id: bar
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Layout.leftMargin: lead
                compact: work.tier !== Workspace.Tier.Wide || work.width < work.wideMin
                words: work.tier === Workspace.Tier.Wide
                texts: de
                controller: fake
            }
            Workspace {
                id: work
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.leftMargin: lead
                tierWidth: width + lead
                texts: de
                controller: fake
                shot: tc.shotRow
            }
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

    // Every shown part is whole inside the workspace and none lies on another.
    function whole(work, names) {
        const boxes = names.map(n => box(work, n)).filter(b => b !== null)
        boxes.forEach(b => inside(work, b))
        boxes.forEach((a, i) => boxes.slice(i + 1).forEach(b => apart(a, b)))
        return boxes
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

    // The settings of a name nobody used: what a first start finds.
    property int fresh: 0
    function freshWindow(w) {
        fresh++
        Qt.application.organization = "klappe-test-fresh-" + fresh
        const work = createTemporaryObject(windowComponent, tc, { width: w, height: 800 })
        win = work
        waitForRendering(work.workspace)
        return work.workspace
    }

    // Every shown part of the tool bar ends inside the bar.
    function barFits(step) {
        const bar = win.bar
        verify(bar.visible)
        for (const item of bar.children) {
            if (!item.visible || item.width <= 0) {
                continue
            }
            verify(item.x + item.width <= bar.width + tolerance, step + ": " + item + " ends at " + (item.x + item.width) + " of " + bar.width)
        }
    }

    function shoot(work, step) {
        const dir = StandardPaths.writableLocation(StandardPaths.TempLocation).toString().replace("file://", "")
        const image = grabImage(win)
        image.save(dir + "/klappe-workspace-" + step + ".png")
    }

    function test_the_steps_follow_the_width() {
        const steps = [[1700, Workspace.Tier.Wide], [1400, Workspace.Tier.Wide],
                       [1399, Workspace.Tier.Medium], [1000, Workspace.Tier.Medium],
                       [999, Workspace.Tier.Narrow], [700, Workspace.Tier.Narrow]]
        for (const [w, tier] of steps) {
            compare(make(w).tier, tier, "width " + w)
        }
    }

    // D-09 and D-11: the module bar takes width, the steps stay those of the window, and at
    // exactly 1400 and 1000 nothing is cut.
    function test_the_steps_are_the_windows_with_a_module_bar() {
        for (const [w, tier] of [[1440, Workspace.Tier.Wide], [1400, Workspace.Tier.Wide], [1399, Workspace.Tier.Medium],
                                 [1000, Workspace.Tier.Medium], [999, Workspace.Tier.Narrow]]) {
            win = createTemporaryObject(windowComponent, tc, { width: w, height: 800, lead: 48 })
            const work = win.workspace
            work.fold("script", false)
            work.fold("shot", false)
            waitForRendering(work)
            compare(work.tier, tier, "window " + w)
            columnsInside(work, "window " + w)
            win.bar.mode = "draw"
            win.bar.tool = "rect"
            waitForRendering(win)
            wait(50)
            barFits("window " + w)
        }
    }

    function test_the_tool_bar_fits_every_step() {
        const setups = [["build", "object"], ["draw", "rect"], ["draw", "select"], ["resolve", "light"], ["stage", "figure"], ["stage", "sketch"]]
        for (const w of [1700, 1400, 1200, 1000, 800, 720]) {
            for (const [mode, tool] of setups) {
                make(w)
                win.bar.mode = mode
                win.bar.tool = tool
                waitForRendering(win)
                wait(50)
                barFits(w + " " + mode + " " + tool)
            }
        }
    }

    function test_the_options_move_into_a_popover_below_wide() {
        const wide = make(1600)
        wide.tool = "select"
        win.bar.mode = "draw"
        win.bar.tool = "rect"
        waitForRendering(win)
        compare(part(win.bar, "optionsButton").visible, false)
        verify(part(win.bar, "colorPicker").visible)

        make(1200)
        win.bar.mode = "draw"
        win.bar.tool = "rect"
        waitForRendering(win)
        const button = part(win.bar, "optionsButton")
        compare(button.visible, true)
        const popover = part(win.bar, "optionsPopover")
        compare(popover.opened, false)

        mouseClick(button)

        tryCompare(popover, "opened", true)
        waitForRendering(win)
        const swatches = part(popover.contentItem, "colorPicker")
        verify(swatches.visible)
        const at = swatches.mapToItem(win, 0, 0)
        verify(at.x >= 0 && at.x + swatches.width <= win.width)
        verify(part(popover.contentItem, "fillBox").visible)
        shoot(win.workspace, "medium-options")
        popover.close()
    }

    // D-47: wide, a tool shows symbol and word; below the wide step the symbol alone.
    function test_tools_show_words_only_wide() {
        for (const [w, display] of [[1700, QQC2.AbstractButton.TextBesideIcon], [1400, QQC2.AbstractButton.TextBesideIcon],
                                    [1399, QQC2.AbstractButton.IconOnly], [800, QQC2.AbstractButton.IconOnly]]) {
            make(w)
            for (const mode of ["build", "stage", "resolve", "draw"]) {
                win.bar.mode = mode
                win.bar.tool = "select"
                waitForRendering(win)
                wait(50)
                const button = part(win.bar, "tool.select")
                compare(win.bar.toolDisplay, display, w + " " + mode)
                // Kante shows the word of a tool whose icon the theme lacks, so only wide can be told apart.
                verify((button.display !== QQC2.AbstractButton.IconOnly) === (display !== QQC2.AbstractButton.IconOnly) || button.iconMissing, w + " " + mode)
                barFits(w + " " + mode)
            }
        }
    }

    // D-47 and D-09: wide, tools whose words do not fit go into the popover, none is cut. With the
    // module bar beside it (D-11) the bar has less than the window's 1400 px; snapping and the grid
    // left the bar (D-48), so at the full 1400 all tools fit.
    function test_wide_tools_without_room_are_in_the_popover() {
        win = createTemporaryObject(windowComponent, tc, { width: 1400, height: 800, lead: 600 })
        win.bar.mode = "draw"
        win.bar.tool = "rect"
        waitForRendering(win)
        wait(50)
        compare(win.workspace.tier, Workspace.Tier.Wide)
        const overflow = win.bar.fitCount < win.bar.shown.length
        compare(part(win.bar, "optionsButton").visible, true, "popover button, fitCount " + win.bar.fitCount)
        verify(overflow, "all tools fit with words at 800 in draw mode")
        barFits("1400 draw rect")
    }

    // Tools the bar has no room for are in the popover, where a click picks them.
    function test_tools_without_room_are_in_the_popover() {
        make(720)
        win.bar.mode = "draw"
        win.bar.tool = "select"
        waitForRendering(win)
        wait(50)
        verify(win.bar.fitCount < win.bar.shown.length, "all " + win.bar.fitCount + " tools fit")
        const hidden = win.bar.shown[win.bar.shown.length - 1].tool.name

        mouseClick(part(win.bar, "optionsButton"))

        const popover = part(win.bar, "optionsPopover")
        tryCompare(popover, "opened", true)
        waitForRendering(win)
        const entry = part(popover.contentItem, "overflow." + hidden)
        verify(entry.visible)
        shoot(win.workspace, "narrow-options")

        // LH-102: an icon alone says its name and key.
        verify(entry.QQC2.ToolTip.text.indexOf("(") > 0, entry.QQC2.ToolTip.text)

        mouseClick(entry)

        compare(win.bar.tool, hidden)
        tryCompare(popover, "opened", false)
    }

    // The bar takes the width of the window: below wide it must not stay at its own size.
    function test_the_bar_has_the_width_of_the_window() {
        make(1200)
        win.bar.mode = "build"
        win.bar.tool = "select"
        waitForRendering(win)
        wait(50)
        compare(win.bar.width, 1200)
        compare(win.bar.fitCount, win.bar.shown.length)

        make(720)
        win.bar.mode = "draw"
        win.bar.tool = "select"
        waitForRendering(win)
        wait(50)
        compare(win.bar.width, 720)
        verify(win.bar.fitCount > 0 && win.bar.fitCount < win.bar.shown.length, "fit " + win.bar.fitCount)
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

    // D-17: the script's empty column reaches the window through the workspace.
    function test_the_empty_script_column_asks_the_window() {
        fake.projectJson = JSON.stringify({ scenes: [{ id: "s15", number: "15", heading: "INT. HOF - TAG", inBook: false }],
                                            plans: [{ id: "plan-a", name: "Plan A", shots: 0 }], plan: "plan-a" })
        fake.sceneId = "s15"
        const keptScript = fake.scriptJson
        fake.scriptJson = "[]"
        const work = make(1600)
        const imports = createTemporaryObject(spyComponent, tc, { target: work, signalName: "scriptImportRequested" })
        const opens = createTemporaryObject(spyComponent, tc, { target: work, signalName: "screenplayRequested" })

        findChild(work, "loadScreenplay").clicked()
        compare(imports.count, 1)

        fake.scriptText = "INT. HOF - TAG #1#\n"
        tryVerify(() => findChild(work, "openScreenplay").visible)
        findChild(work, "openScreenplay").clicked()
        compare(opens.count, 1)

        fake.scriptJson = keptScript
        fake.projectJson = ""
        fake.sceneId = ""
        fake.scriptText = ""
    }

    Component {
        id: spyComponent
        SignalSpy {}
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
            barFits(String(w))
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

    // D-05: the shot list's view and order are kept like the widths.
    function test_the_shot_view_and_order_stay_for_the_next_window() {
        const work = make(1600)
        const panel = part(work, "shotSlot").item
        compare(work.shotView, "tiles")

        panel.viewPicked("table")
        panel.orderPicked("shooting")
        compare(panel.view, "table")
        compare(panel.order, "shooting")
        wait(50)
        win.destroy()
        wait(50)

        const next = createTemporaryObject(windowComponent, tc, { width: 1600, height: 800 }).workspace

        compare(next.shotView, "table")
        compare(next.shotOrder, "shooting")
    }

    function test_play_and_zoom_reach_the_timeline_and_the_plan() {
        const work = make(1600)
        const line = part(work, "timeline")
        const canvas = part(work, "planCanvas")
        const before = canvas.zoom

        work.togglePlay()
        verify(line.playing)
        work.togglePlay()
        verify(!line.playing)

        work.zoomPlan("in")
        verify(canvas.zoom > before)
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
            verify(barAt.x < work.width / 4, "scale bar at the left")
            verify(clusterAt.x + cluster.width <= work.width + tolerance && clusterAt.x > work.width / 2, "cluster at the right")
            for (const name of ["scriptColumn", "shotColumn"]) {
                const column = box(work, name)
                verify(column.y + column.h <= Math.min(barAt.y, clusterAt.y) + tolerance, name + " lies on the plan's controls")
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

    function test_a_script_chip_reaches_the_controller() {
        const work = make(1600)

        verify(part(work, "scriptSlot").item)
        compare(part(work, "shotSlot").item.shot.id, "s12-3")
    }

    // DB-63: a chip shows its link on the plan; the plan and the script ask each other in
    // every step of the layout.
    function test_a_chip_shows_its_link() {
        const work = make(1600)
        fake.calls = []

        part(work, "chip").clicked()

        compare(fake.calls, [["link", "shot", "s12-1", 0]])
    }

    // D-14: the left column has the tabs "Szenen" and "Text"; "Text" is the default.
    function test_the_left_column_opens_on_the_text() {
        const work = make(1600)

        compare(work.leftTab, "text")
        compare(findChild(work, "leftTabs").currentIndex, 1)
        verify(part(work, "lineList") !== null)
        verify(!findChild(work, "sceneRows").visible)
    }

    function test_the_tabs_switch_between_the_scenes_and_the_text() {
        fake.projectJson = JSON.stringify({ scenes: [{ id: "s15", number: "15", heading: "INT. HOF - TAG",
                                                       inBook: true, plans: 1, shots: 0 }] })
        const work = make(1600)
        const tabs = findChild(work, "leftTabs")

        tabs.activated(0)

        compare(work.leftTab, "scenes")
        verify(findChild(work, "sceneRows").visible)
        compare(findChild(work, "sceneRows").count, 1)
        verify(!part(work, "lineList").visible)

        tabs.activated(1)

        compare(work.leftTab, "text")
        verify(part(work, "lineList").visible)
        verify(!findChild(work, "sceneRows").visible)
        fake.projectJson = ""
    }

    function test_the_scene_list_is_in_every_step() {
        for (const width of [1600, 1200, 800]) {
            const work = make(width)
            work.leftTab = "scenes"
            work.setArea("script", true)

            tryVerify(() => findChild(work, "sceneRows") !== null && findChild(work, "sceneRows").visible,
                      5000, "scene list at " + width)
        }
    }

    function test_the_tab_stays_for_the_next_window() {
        const work = make(1600)
        work.leftTab = "scenes"
        wait(50)
        win.destroy()
        wait(50)

        const next = createTemporaryObject(windowComponent, tc, { width: 1600, height: 800 }).workspace

        compare(next.leftTab, "scenes")
        next.leftTab = "text"
    }

    // A jump to a script line shows the text, whichever tab was open.
    function test_a_jump_to_the_script_opens_the_text_tab() {
        const work = make(1600)
        work.leftTab = "scenes"

        work.revealScript(1)

        compare(work.leftTab, "text")
        tryVerify(() => part(work, "lineList").activeFocus)
    }

    // The grip names what the left column shows now.
    function test_the_left_grip_follows_the_column_tab() {
        for (const width of [1600, 1200, 800]) {
            const work = make(width)

            work.leftTab = "text"
            compare(part(work, "scriptGrip").title, "Drehbuch")

            work.leftTab = "scenes"
            compare(part(work, "scriptGrip").title, "Szenen")
            work.leftTab = "text"
        }
    }

    function test_the_script_is_shown_in_every_step() {
        for (const width of [1600, 1200, 800]) {
            const work = make(width)

            work.revealScript(1)
            tryVerify(() => work.scriptShown)
            tryVerify(() => part(work, "lineList").activeFocus, 5000, "line list focus at " + width)
            compare(part(work, "lineList").currentIndex, 1)

            work.revealScript(-1)
            tryVerify(() => part(work, "sceneHead").activeFocus, 5000, "head focus at " + width)
        }
    }

    function test_the_plan_is_shown_from_the_script() {
        withPlan()
        const work = make(800)

        work.setArea("script", true)
        tryVerify(() => part(work, "scriptColumn").visible)
        work.revealPlan()

        verify(part(work, "plan").visible)
        tryVerify(() => part(work, "planCanvas").activeFocus)
        work.setArea("script", false)
        fake.planJson = ""
    }
}
