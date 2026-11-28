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

    // D-49: the shot area names the scene on view above its tiles and table.
    function test_the_shot_area_gets_the_scene_on_view() {
        fake.projectJson = JSON.stringify({ scenes: [{ id: "s15", number: "15", heading: "INT. HOF - TAG", inBook: true,
                                                       locationName: "Hof Weber", synopsis: "Ein Streit." }] })
        fake.sceneId = "s15"
        const work = make(1600)

        const head = part(work, "shotSlot").item.scene
        compare(head.number, "15")
        compare(head.locationName, "Hof Weber")
        compare(head.synopsis, "Ein Streit.")

        fake.projectJson = ""
        fake.sceneId = ""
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

    // The grip names the column, as the View menu does (toggle.script), whatever tab it shows.
    function test_the_left_grip_is_named_after_the_column_not_the_tab() {
        for (const width of [1600, 1200, 800]) {
            const work = make(width)

            for (const tab of ["text", "scenes"]) {
                work.leftTab = tab
                compare(part(work, "scriptGrip").title, "Drehbuch", tab + " at " + width)
                compare(part(work, "scriptGrip").Accessible.name, "Drehbuch")
            }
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
