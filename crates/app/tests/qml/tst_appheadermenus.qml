import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import "../../qml"

// The menus of AppHeader: the exports, the view menu, undo and redo, and the palette button.
TestCase {
    id: tc
    name: "AppHeaderMenus"
    width: 1000
    height: 600
    when: windowShown
    visible: true

    FakeHeaderController { id: fake }

    QtObject {
        id: fakeTools
        property string tool: "select"
        property string mode: "build"
        property bool enabled: true
        readonly property var names: ["select", "wall", "camera"]
        readonly property var keys: ["V", "W", "C"]
        readonly property var modes: ["build", "stage", "resolve", "draw"]
        readonly property var modeKeys: ["1", "2", "3", "4"]
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: headerComponent
        AppHeader {
            controller: fake
            texts: de
            tools: fakeTools
            width: tc.width
        }
    }

    SignalSpy { id: viewSpy; signalName: "viewToggled" }
    SignalSpy { id: orderSpy; signalName: "shotOrderPicked" }

    // Stands for the plan's canvas, which takes Space itself (held, it pans).
    Item { id: fakeCanvas; objectName: "planCanvas"; width: 10; height: 10 }

    function init() {
        fake.loaded = true
        fake.title = "Wartburg"
        fake.sceneId = "s12"
        fake.status = ""
        fake.dirty = false
        fake.canUndo = true
        fake.canRedo = true
        fake.hasBackground = false
        fake.viewFree = false
        fake.missingHeights = 0
        fake.calls = []
        fake.selectedKey = ""
        fake.curve = ""
        fake.plan = "plan-a"
        fake.projectJson = JSON.stringify({ scenes: fake.scenes, plans: fake.plans, plan: fake.plan, formats: fake.formats, report_formats: fake.reportFormats,
                                            reports_ready: fake.reportsReady, video: fake.video })
        fakeTools.tool = "select"
        fakeTools.mode = "build"
        fakeTools.enabled = true
    }

    function make() {
        const header = createTemporaryObject(headerComponent, tc)
        verify(header)
        for (const spy of [viewSpy, orderSpy]) {
            spy.target = header
            spy.clear()
        }
        return header
    }

    // An entry of a menu: found by its object name, the menu opened so that it shows.
    function entry(header, menuName, name) {
        const button = findChild(header, menuName)
        verify(button, menuName)
        button.menu.open()
        const found = findChild(button.menu.contentItem, name) || findChild(button.menu, name)
        verify(found, name)
        return found
    }

    function pick(header, menuName, name) {
        const item = entry(header, menuName, name)
        verify(item.enabled, name)
        // Not a click: a theme with native menus takes none from a test.
        verify(item.action, name + " runs an action")
        item.action.trigger()
        header.children.forEach(c => { if (c.menu) { c.menu.close() } })
    }

    function test_the_exports_ask_for_paper_and_file() {
        const header = make()
        const dialog = findChild(header, "exportDialog")

        // The plan exports ask for the paper first, the shot list for the file only.
        for (const kind of ["pdf", "png", "svg"]) {
            pick(header, "exportMenu", kind)
            compare(dialog.kind, kind)
            tryCompare(dialog, "opened", true)
            dialog.close()
            tryCompare(dialog, "opened", false)
        }
        pick(header, "exportMenu", "csv")
        compare(dialog.kind, "csv")
        verify(!dialog.opened)
        // The shot list asks for the file straight away (QA Q1-01).
        const files = findChild(dialog, "files")
        tryCompare(files, "visible", true)
        files.close()
        tryCompare(files, "visible", false)
        back()

        // Nothing is written before a file is chosen.
        compare(fake.calls, [])
    }

    function test_the_list_and_frame_exports_are_in_the_menu() {
        const header = make()
        const dialog = findChild(header, "exportDialog")

        // The lists ask for the file only, the frames (a folder) for the paper first.
        const files = findChild(dialog, "files")
        for (const kind of ["ods", "xlsx"]) {
            pick(header, "exportMenu", kind)
            compare(dialog.kind, kind)
            verify(!dialog.opened)
            tryCompare(files, "visible", true)
            files.close()
            tryCompare(files, "visible", false)
            back()
        }
        pick(header, "exportMenu", "frames")
        compare(dialog.kind, "frames")
        tryCompare(dialog, "opened", true)
        dialog.close()
        tryCompare(dialog, "opened", false)

        for (const id of ["export.ods", "export.xlsx", "export.frames"]) {
            verify(header.commandPalette.commands.some(c => c.id === id), id)
        }

        dialog.kind = "ods"
        dialog.save("file:///work/Liste.ods")
        dialog.kind = "xlsx"
        dialog.save("file:///work/Liste.xlsx")
        dialog.kind = "frames"
        dialog.save("file:///work/Wartburg")

        compare(fake.calls, [["exportTo", "ods", "cut", "a4-landscape", "file:///work/Liste.ods"],
                             ["exportTo", "xlsx", "cut", "a4-landscape", "file:///work/Liste.xlsx"],
                             ["exportTo", "frames", "cut", "a4-landscape", "file:///work/Wartburg"]])
    }

    // LH-86: the 3D view as it is on screen (so only in 3D) and the camera view, as PNG: both ask
    // for the file only and are in the palette.
    function test_the_view_exports_are_in_the_menu() {
        const header = make()
        const dialog = findChild(header, "exportDialog")

        verify(!entry(header, "exportMenu", "view3d").enabled)
        verify(entry(header, "exportMenu", "camera").enabled)
        pick(header, "exportMenu", "camera")
        compare(dialog.kind, "camera")
        verify(!dialog.opened)

        fake.viewFree = true
        verify(entry(header, "exportMenu", "view3d").enabled)
        pick(header, "exportMenu", "view3d")
        compare(dialog.kind, "view3d")
        verify(!dialog.opened)

        for (const id of ["export.view3d", "export.camera"]) {
            verify(header.commandPalette.commands.some(c => c.id === id), id)
        }

        dialog.kind = "view3d"
        dialog.save("file:///work/Wartburg-3d.png")
        dialog.kind = "camera"
        dialog.save("file:///work/Wartburg-camera.png")

        compare(fake.calls, [["exportTo", "view3d", "cut", "a4-landscape", "file:///work/Wartburg-3d.png"],
                             ["exportTo", "camera", "cut", "a4-landscape", "file:///work/Wartburg-camera.png"]])
    }

    // LH-84: the video asks for rate, size and range, then for the file; it is in the palette.
    function test_the_video_export_is_in_the_menu() {
        const header = make()
        const dialog = findChild(header, "exportDialog")

        verify(entry(header, "exportMenu", "video").enabled)
        pick(header, "exportMenu", "video")
        compare(dialog.kind, "mp4")
        tryCompare(dialog, "opened", true)
        compare(findChild(dialog.contentItem, "videoSize").model, ["1280 × 720", "1920 × 1080", "3840 × 2160"])
        verify(header.commandPalette.commands.some(c => c.id === "export.mp4"))

        dialog.save("file:///work/Wartburg.mp4")

        compare(fake.calls, [["exportVideo", 25, "1080p", "whole", "", 0, 20, "file:///work/Wartburg.mp4"]])
        dialog.close()
    }

    // LH-84: a running video can be stopped from the menu and the palette, and only then; a
    // second one waits for it.
    function test_a_running_video_can_be_stopped() {
        const header = make()
        const stop = () => header.commandPalette.commands.find(c => c.id === "export.mp4Cancel")

        verify(!entry(header, "exportMenu", "videoCancel").visible)
        verify(stop().enabled === false)

        fake.videoRunning = true
        verify(entry(header, "exportMenu", "videoCancel").visible)
        verify(!entry(header, "exportMenu", "video").enabled)
        verify(stop().enabled !== false)
        pick(header, "exportMenu", "videoCancel")

        compare(fake.calls, [["cancelVideo"]])
        fake.videoRunning = false
    }

    // K-53: the revisions report needs a locked version; the menu entry and the palette know.
    function test_the_revisions_report_needs_a_locked_version() {
        const header = make()
        const dialog = findChild(header, "exportDialog")
        const files = findChild(dialog, "files")

        verify(!entry(header, "exportMenu", "reportRevisionen").enabled)
        header.children.forEach(c => { if (c.menu) { c.menu.close() } })

        fake.projectJson = JSON.stringify({ scenes: fake.scenes, plans: fake.plans, plan: fake.plan, formats: fake.formats,
                                            report_formats: fake.reportFormats, script_versions: [{ id: "v1", name: "Eins", date: "2026-12-23", color: "white" }],
                                            reports_ready: fake.reportsReadyWithVersion, video: fake.video })
        pick(header, "exportMenu", "reportRevisionen")
        compare(dialog.report, "revisionen")
        tryCompare(files, "visible", true)
        compare(files.currentFile.toString(), "file:///work/revisionen.pdf")
        files.close()
        tryCompare(files, "visible", false)
        back()
        verify(header.commandPalette.commands.some(c => c.id === "report.revisionen"))
    }

    // The reports are in the palette in one order, with and without a project; without one they are
    // locked, and the revisions report is locked until a version is locked.
    function test_the_report_commands_follow_the_project() {
        const ids = ["szenen", "spielorte", "figuren", "auszug", "kontakte", "statistik", "dialog", "notizen",
                     "revisionen", "elemente"].map(n => "report." + n)
        const listed = header => header.commands.filter(c => c.id.startsWith("report."))
        const enabled = header => listed(header).filter(c => c.enabled).map(c => c.id)
        const projectJson = fake.projectJson
        const header = make()

        compare(listed(header).map(c => c.id), ids)
        compare(listed(header).map(c => c.text), ids.map(i => de.t(i)))
        verify(listed(header).every(c => c.group === listed(header)[0].group))
        compare(enabled(header), ids.filter(i => i !== "report.revisionen"))

        fake.projectJson = JSON.stringify({ scenes: fake.scenes, plans: fake.plans, plan: fake.plan, formats: fake.formats,
                                            report_formats: fake.reportFormats, script_versions: [{ id: "v1", name: "Eins", date: "2026-12-23", color: "white" }],
                                            reports_ready: fake.reportsReadyWithVersion, video: fake.video })
        compare(enabled(header), ids)

        fake.loaded = false
        fake.projectJson = ""
        compare(listed(header).map(c => c.id), ids)
        compare(enabled(header), [])

        const fresh = make()
        compare(listed(fresh).map(c => c.id), ids)
        compare(enabled(fresh), [])
        fake.projectJson = projectJson
    }

    // The export menu lists the reports in the order of the palette.
    function test_the_export_menu_lists_the_reports_in_order() {
        const header = make()
        const button = findChild(header, "exportMenu")
        const names = ["reportSzenen", "reportSpielorte", "reportFiguren", "reportAuszug", "reportKontakte",
                       "reportStatistik", "reportDialog", "reportNotizen", "reportRevisionen", "reportElemente"]
        button.menu.open()
        const found = names.map(n => findChild(button.menu.contentItem, n) || findChild(button.menu, n))

        verify(found.every(f => f))
        compare(found.map(f => f.text), listedTexts(header))
        header.children.forEach(c => { if (c.menu) { c.menu.close() } })
    }

    function listedTexts(header) {
        return header.commands.filter(c => c.id.startsWith("report.")).map(c => c.text)
    }

    // DB-61: the reports sit under the outputs and in the palette; they ask for the file
    // only, and the extension typed (else the filter's) sets the format.
    function test_the_reports_are_in_the_menu() {
        const header = make()
        const dialog = findChild(header, "exportDialog")
        const files = findChild(dialog, "files")
        const reports = { reportSzenen: "szenen", reportSpielorte: "spielorte",
                          reportFiguren: "figuren", reportAuszug: "auszug",
                          reportKontakte: "kontakte", reportStatistik: "statistik",
                          reportNotizen: "notizen", reportElemente: "elemente" }

        for (const name in reports) {
            verify(entry(header, "exportMenu", name).enabled, name)
            pick(header, "exportMenu", name)
            compare(dialog.report, reports[name])
            verify(!dialog.opened)
            tryCompare(files, "visible", true)
            compare(files.nameFilters.length, 4)
            compare(files.currentFile.toString(), "file:///work/" + reports[name] + ".pdf")
            files.close()
            tryCompare(files, "visible", false)
            back()
            verify(header.commandPalette.commands.some(c => c.id === "report." + reports[name]), name)
        }

        // The dialogue report asks for the character first (`tst_exportdialog.qml`).
        verify(entry(header, "exportMenu", "reportDialog").enabled)
        verify(header.commandPalette.commands.some(c => c.id === "report.dialog"))

        dialog.report = "szenen"
        dialog.save("file:///work/Liste.CSV")
        dialog.save("file:///work/Liste")
        compare(fake.calls, [["exportReport", "szenen", "csv", "file:///work/Liste.CSV"],
                             ["exportReport", "szenen", "pdf", "file:///work/Liste"]])
    }

    function test_the_exports_use_the_shot_order() {
        const header = make()
        const dialog = findChild(header, "exportDialog")

        dialog.kind = "pdf"
        dialog.save("file:///work/a.pdf")
        header.shotOrder = "shooting"
        dialog.save("file:///work/b.pdf")
        dialog.kind = "csv"
        dialog.save("file:///work/b.csv")

        compare(fake.calls, [["exportTo", "pdf", "cut", "a4-landscape", "file:///work/a.pdf"],
                             ["exportTo", "pdf", "shooting", "a4-landscape", "file:///work/b.pdf"],
                             ["exportTo", "csv", "shooting", "a4-landscape", "file:///work/b.csv"]])
    }

    function test_ctrl_p_is_the_key_of_the_pdf_export() {
        const header = make()
        const pdf = header.commandPalette.commands.find(c => c.id === "export.pdf")

        compare(pdf.keys, "Strg+P")
    }

    function test_the_view_menu_toggles_the_areas() {
        const header = make()
        verify(entry(header, "viewMenu", "script").checked)

        pick(header, "viewMenu", "script")
        pick(header, "viewMenu", "timeline")

        compare(viewSpy.count, 2)
        compare(Array.from(viewSpy.signalArguments[0]), ["script", false])
        compare(Array.from(viewSpy.signalArguments[1]), ["timeline", false])
    }

    // D-71: the focus key hides the columns and the timeline; it is in the View menu, the palette
    // and the list of keys.
    function test_the_focus_command_has_its_key_and_asks_the_window() {
        const header = make()
        header.texts = en
        const command = header.commandPalette.commands.find(c => c.id === "view.focus")

        verify(command, "the palette lists it")
        compare(command.keys, "Ctrl+Shift+F")
        verify(!entry(header, "viewMenu", "focus").checked)

        pick(header, "viewMenu", "focus")
        header.focused = true

        compare(Array.from(viewSpy.signalArguments[0]), ["focus", true])
        verify(entry(header, "viewMenu", "focus").checked)
    }

    function test_the_view_menu_ticks_the_areas_shown() {
        const header = make()
        header.showShot = false

        verify(entry(header, "viewMenu", "script").checked)
        verify(!entry(header, "viewMenu", "shot").checked)
        verify(entry(header, "viewMenu", "timeline").checked)
    }

    function test_the_view_menu_picks_the_shot_order() {
        const header = make()
        verify(entry(header, "viewMenu", "cut").checked)
        verify(!entry(header, "viewMenu", "shooting").checked)

        pick(header, "viewMenu", "shooting")

        compare(orderSpy.count, 1)
        compare(Array.from(orderSpy.signalArguments[0]), ["shooting"])
    }

    function test_undo_and_redo_are_icon_buttons_with_their_keys_in_the_tooltip() {
        const header = make()
        const undo = findChild(header, "undo")
        const redo = findChild(header, "redo")

        compare(undo.icon.name, "edit-undo")
        compare(redo.icon.name, "edit-redo")
        compare(undo.text, "Rückgängig")
        mouseClick(undo)
        mouseClick(redo)

        compare(fake.calls, [["undo"], ["redo"]])
    }

    // LH-103: the tooltips name the step; without a text for it the plain name and key stay.
    function test_undo_and_redo_tooltips_name_the_step() {
        const header = make()
        const undo = findChild(header, "undo")
        const redo = findChild(header, "redo")
        compare(undo.QQC2.ToolTip.text, "Rückgängig (Strg+Z)")
        fake.undoStep = "Shift"
        fake.redoStep = "AddObject"
        compare(undo.QQC2.ToolTip.text, "Rückgängig: Verschieben (Strg+Z)")
        compare(redo.QQC2.ToolTip.text, "Wiederholen: Objekt setzen (Strg+Umschalt+Z)")
        fake.undoStep = "NoSuchStep"
        compare(undo.QQC2.ToolTip.text, "Rückgängig (Strg+Z)")
        fake.undoStep = fake.redoStep = ""
    }

    function test_undo_and_redo_wait_for_something_to_undo() {
        const header = make()
        fake.canUndo = false
        fake.canRedo = false

        verify(!findChild(header, "undo").enabled)
        verify(!findChild(header, "redo").enabled)
    }

    function test_ctrl_z_undoes_and_ctrl_k_opens_the_palette() {
        const header = make()

        keyClick(Qt.Key_Z, Qt.ControlModifier)
        compare(fake.calls, [["undo"]])

        keyClick(Qt.Key_K, Qt.ControlModifier)
        tryCompare(header.commandPalette, "opened", true)
    }

    function test_the_palette_button_opens_it() {
        const header = make()

        mouseClick(findChild(header, "paletteButton"))

        tryCompare(header.commandPalette, "opened", true)
    }

    // The file dialog is a window of its own; once it closes, a window manager hands the keys
    // back to the main window. The test does that itself.
    function back() {
        tc.Window.window.requestActivate()
        tryCompare(tc.Window.window, "active", true)
    }
}
