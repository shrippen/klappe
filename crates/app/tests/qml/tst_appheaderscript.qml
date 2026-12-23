import QtQuick
import QtTest
import "../../qml"

// AppHeader and the screenplay (E-09): "Load screenplay …" in the File menu and the palette,
// Save sends what was typed first (the modules: tst_modulebar.qml).
TestCase {
    id: tc
    name: "AppHeaderScript"
    width: 1000
    height: 600
    when: windowShown
    visible: true

    FakeHeaderController { id: fake }
    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: headerComponent
        AppHeader { controller: fake; texts: de; width: tc.width }
    }

    SignalSpy { id: importSpy; signalName: "scriptImportRequested" }
    SignalSpy { id: titleSpy; signalName: "titlePageRequested" }
    SignalSpy { id: viewSpy; signalName: "viewToggled" }
    SignalSpy { id: flushSpy; signalName: "flushRequested" }

    function init() {
        fake.loaded = true
        fake.calls = []
    }

    function make() {
        const header = createTemporaryObject(headerComponent, tc)
        verify(header)
        for (const spy of [importSpy, titleSpy, viewSpy, flushSpy]) {
            spy.target = header
            spy.clear()
        }
        return header
    }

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
        item.action.trigger()
        header.children.forEach(c => { if (c.menu) { c.menu.close() } })
    }

    function test_the_file_menu_loads_a_screenplay() {
        const header = make()

        compare(entry(header, "fileMenu", "scriptImport").text, "Drehbuch laden …")
        pick(header, "fileMenu", "scriptImport")

        compare(importSpy.count, 1)
    }

    function test_the_file_menu_asks_for_the_title_page() {
        const header = make()

        compare(entry(header, "fileMenu", "titlePage").text, "Titelseite")
        pick(header, "fileMenu", "titlePage")

        compare(titleSpy.count, 1)
        const found = header.commands.find(c => c.id === "script.titlePage")
        verify(found)
        verify(found.enabled)
    }

    function test_the_entry_is_in_the_palette() {
        const header = make()

        const found = header.commands.find(c => c.id === "script.import")
        verify(found)
        compare(found.text, "Drehbuch laden …")
        verify(found.enabled)
    }

    function test_it_is_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        compare(entry(header, "fileMenu", "scriptImport").text, "Load screenplay …")
    }

    function test_a_locked_window_cannot_load() {
        const header = make()
        header.locked = true

        verify(!entry(header, "fileMenu", "scriptImport").enabled)
    }

    function test_save_sends_the_typing_first() {
        const header = make()

        pick(header, "fileMenu", "save")

        compare(flushSpy.count, 1)
        compare(fake.calls, [["save"]])
    }

    // K-13: the Word file asks numbers and notes first.
    function test_the_export_menu_outputs_a_word_file() {
        const header = make()

        compare(entry(header, "exportMenu", "scriptWord").text, "Drehbuch als Word-Datei …")
        verify(header.commands.find(c => c.id === "export.docx"))
        pick(header, "exportMenu", "scriptWord")

        const dialog = findChild(header, "scriptWordDialog")
        tryCompare(dialog, "opened", true)
        compare(fake.calls, [])
        dialog.close()
    }

    // DB-70: the output menu has a section for the screenplay; its entry asks how first.
    function test_the_export_menu_outputs_the_screenplay() {
        const header = make()

        const item = entry(header, "exportMenu", "scriptPdf")
        compare(item.text, "Drehbuch als PDF …")
        pick(header, "exportMenu", "scriptPdf")

        const dialog = findChild(header, "scriptPdfDialog")
        tryCompare(dialog, "opened", true)
        // Starts from the project's paper.
        compare(dialog.paper, "letter")
        compare(fake.calls, [])
        dialog.close()
    }

    function test_the_screenplay_pdf_is_in_the_palette() {
        const header = make()

        const found = header.commands.find(c => c.id === "export.scriptpdf")
        verify(found)
        compare(found.text, "Drehbuch als PDF …")
        verify(found.enabled)
    }

    function test_the_screenplay_pdf_is_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        compare(entry(header, "exportMenu", "scriptPdf").text, "Screenplay as PDF …")
    }

    // K-18: the treatment sits under the screenplay; it asks the paper only, then the file.
    function test_the_export_menu_outputs_the_treatment() {
        const header = make()

        const item = entry(header, "exportMenu", "treatmentPdf")
        compare(item.text, "Treatment als PDF …")
        pick(header, "exportMenu", "treatmentPdf")

        const dialog = findChild(header, "treatmentPdfDialog")
        tryCompare(dialog, "opened", true)
        compare(dialog.paper, "letter")
        verify(!findChild(dialog, "numbers").visible)
        verify(!findChild(dialog, "header").visible)
        verify(!findChild(dialog, "revisions").visible)
        compare(dialog.title, "Treatment ausgeben")
        compare(fake.calls, [])

        dialog.paper = "a4"
        dialog.save("file:///work/Wartburg.pdf")
        compare(fake.calls, [["exportTreatment", "a4", "file:///work/Wartburg.pdf"]])
        dialog.close()
    }

    function test_the_treatment_is_in_the_palette_and_english_too() {
        const header = make()

        const found = header.commands.find(c => c.id === "export.treatmentpdf")
        verify(found)
        compare(found.text, "Treatment als PDF …")
        verify(found.enabled)
        const english = createTemporaryObject(headerComponent, tc, { texts: en })
        compare(entry(english, "exportMenu", "treatmentPdf").text, "Treatment as PDF …")
    }

    // DB-72: next to the PDF, the Final Draft file; it asks for the file only.
    function test_the_export_menu_outputs_the_screenplay_as_fdx() {
        const header = make()

        const item = entry(header, "exportMenu", "scriptFdx")
        compare(item.text, "Drehbuch als Final Draft …")
        pick(header, "exportMenu", "scriptFdx")

        const files = findChild(header, "scriptFdxDialog")
        tryCompare(files, "visible", true)
        compare(files.currentFile.toString(), "file:///work/Wartburg.fdx")
        files.close()
        tryCompare(files, "visible", false)
        tc.Window.window.requestActivate()
        tryCompare(tc.Window.window, "active", true)
        compare(fake.calls, [])
    }

    function test_the_screenplay_fdx_is_in_the_palette() {
        const header = make()

        const found = header.commands.find(c => c.id === "export.scriptfdx")
        verify(found)
        compare(found.text, "Drehbuch als Final Draft …")
        verify(found.enabled)
    }

    function test_the_screenplay_fdx_is_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        compare(entry(header, "exportMenu", "scriptFdx").text, "Screenplay as Final Draft …")
    }

    // K-07: under the Final Draft file, the Fade In file; it asks for the file only.
    function test_the_export_menu_outputs_the_screenplay_as_fade_in() {
        const header = make()

        compare(entry(header, "exportMenu", "scriptFadeIn").text, "Drehbuch als Fade In …")
        pick(header, "exportMenu", "scriptFadeIn")

        const files = findChild(header, "scriptFadeInDialog")
        tryCompare(files, "visible", true)
        compare(files.currentFile.toString(), "file:///work/Wartburg.fadein")
        files.close()
        tryCompare(files, "visible", false)
        tc.Window.window.requestActivate()
        tryCompare(tc.Window.window, "active", true)
        compare(fake.calls, [])
    }

    function test_the_screenplay_fade_in_is_in_the_palette() {
        const header = make()

        const found = header.commands.find(c => c.id === "export.scriptfadein")
        verify(found)
        compare(found.text, "Drehbuch als Fade In …")
        verify(found.enabled)
    }

    function test_the_screenplay_fade_in_is_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        compare(entry(header, "exportMenu", "scriptFadeIn").text, "Screenplay as Fade In …")
    }

    // K-09: under the Fade In file, the unpacked Open Screenplay file.
    function test_the_export_menu_outputs_the_screenplay_as_osf() {
        const header = make()

        compare(entry(header, "exportMenu", "scriptOsf").text, "Drehbuch als Open Screenplay …")
        pick(header, "exportMenu", "scriptOsf")

        const files = findChild(header, "scriptOsfDialog")
        tryCompare(files, "visible", true)
        compare(files.currentFile.toString(), "file:///work/Wartburg.osf")
        files.close()
        tryCompare(files, "visible", false)
        tc.Window.window.requestActivate()
        tryCompare(tc.Window.window, "active", true)
        compare(fake.calls, [])
    }

    function test_the_screenplay_osf_is_in_the_palette_and_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        const found = header.commands.find(c => c.id === "export.scriptosf")
        verify(found)
        compare(found.text, "Screenplay as Open Screenplay …")
        compare(entry(header, "exportMenu", "scriptOsf").text, "Screenplay as Open Screenplay …")
    }

    // The screenplay's files are in the palette, locked, with and without a project, and closing
    // a project leaves exactly three.
    function test_the_screenplay_files_stay_in_the_palette_without_a_project() {
        const ids = ["export.scriptfdx", "export.scriptfadein", "export.scriptosf"]
        const listed = header => header.commands.filter(c => c.id.startsWith("export.script") && c.id !== "export.scriptpdf")
        const projectJson = fake.projectJson
        const header = make()
        compare(listed(header).map(c => c.id), ids)
        verify(listed(header).every(c => c.enabled))

        fake.loaded = false
        fake.projectJson = ""
        compare(listed(header).map(c => c.id), ids)
        verify(listed(header).every(c => !c.enabled))

        const fresh = make()
        compare(listed(fresh).map(c => c.id), ids)
        verify(listed(fresh).every(c => !c.enabled))
        fake.projectJson = projectJson
    }

    // D-36: "Fountain-Quelltext" in the View menu and the palette, for the flowing text of the
    // screenplay only; the editor keeps the state.
    function test_the_view_menu_switches_to_the_source() {
        const header = make()
        header.module = "screenplay"

        const item = entry(header, "viewMenu", "scriptSource")
        compare(item.text, "Fountain-Quelltext")
        verify(item.enabled)
        verify(item.checkable)
        verify(!item.checked)
        pick(header, "viewMenu", "scriptSource")

        compare(viewSpy.count, 1)
        compare(viewSpy.signalArguments[0][0], "scriptSource")
        compare(viewSpy.signalArguments[0][1], true)
    }

    // K-23: the format check opens from the view menu and the palette.
    function test_the_view_menu_and_the_palette_open_the_format_check() {
        const header = make()
        header.module = "screenplay"

        const item = entry(header, "viewMenu", "scriptLint")
        compare(item.text, "Formfehler finden")
        verify(item.enabled)
        pick(header, "viewMenu", "scriptLint")

        compare(viewSpy.count, 1)
        compare(viewSpy.signalArguments[0][0], "scriptLint")
        const found = header.commands.find(c => c.id === "script.lint")
        verify(found)
        compare(found.text, "Formfehler finden")

        header.module = "stellprobe"
        verify(!entry(header, "viewMenu", "scriptLint").enabled)
    }

    // K-48: go to a scene, a page or a minute opens from the view menu, the palette and Ctrl+G,
    // in both layouts of the screenplay, and from no other module.
    function test_the_view_menu_the_palette_and_ctrl_g_open_go_to() {
        const header = make()
        header.module = "screenplay"

        const item = entry(header, "viewMenu", "scriptGoto")
        compare(item.text, "Gehe zu Szene, Seite, Minute")
        verify(item.enabled)
        pick(header, "viewMenu", "scriptGoto")
        compare(viewSpy.count, 1)
        compare(viewSpy.signalArguments[0][0], "scriptGoto")

        const found = header.commands.find(c => c.id === "script.goto")
        verify(found)
        compare(found.text, "Gehe zu Szene, Seite, Minute")
        compare(found.keys, header.keyName("Ctrl+G"))

        header.scriptFlow = false
        verify(entry(header, "viewMenu", "scriptGoto").enabled)

        header.module = "stellprobe"
        verify(!entry(header, "viewMenu", "scriptGoto").enabled)
    }

    function test_ctrl_g_asks_for_go_to_in_the_screenplay_only() {
        const header = make()
        header.module = "screenplay"
        tc.Window.window.requestActivate()
        tryCompare(tc.Window.window, "active", true)

        keyClick(Qt.Key_G, Qt.ControlModifier)
        compare(viewSpy.count, 1)
        compare(viewSpy.signalArguments[0][0], "scriptGoto")

        viewSpy.clear()
        header.module = "stellprobe"
        keyClick(Qt.Key_G, Qt.ControlModifier)
        compare(viewSpy.count, 0)
    }

    function test_the_source_switch_shows_its_state() {
        const header = make()
        header.module = "screenplay"
        header.showScriptSource = true

        verify(entry(header, "viewMenu", "scriptSource").checked)
    }

    function test_the_source_switch_is_in_the_palette() {
        const header = make()
        header.module = "screenplay"

        const found = header.commands.find(c => c.id === "script.source")
        verify(found)
        compare(found.text, "Fountain-Quelltext")
        verify(found.enabled)
    }

    function test_the_source_switch_wants_the_flowing_text_of_the_screenplay() {
        const header = make()
        header.module = "stellprobe"
        verify(!entry(header, "viewMenu", "scriptSource").enabled)

        header.module = "screenplay"
        header.scriptFlow = false
        verify(!entry(header, "viewMenu", "scriptSource").enabled)
        header.scriptFlow = true
        verify(entry(header, "viewMenu", "scriptSource").enabled)
    }

    function test_the_source_switch_is_english_too() {
        const header = createTemporaryObject(headerComponent, tc, { texts: en })

        compare(entry(header, "viewMenu", "scriptSource").text, "Fountain source")
    }
}
