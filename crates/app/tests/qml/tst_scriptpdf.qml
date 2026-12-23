import QtQuick
import QtTest
import QtQuick.Layouts
import "../../qml"

// ScriptPdfDialog (DB-70, D-81): every setting on the left, the page as it prints on the right;
// then a file, or a folder for several recipients. The file dialogs are the platform's; the
// tests hand them the choice with `save` and `saveFolder`.
TestCase {
    id: tc
    name: "ScriptPdfDialog"
    width: 1000
    height: 700
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property int editRevision: 0
        property var lines: ({})
        /// The speakers and the team of the book.
        property var figures: []
        property var team: []
        /// The locked versions.
        property var locked: []
        /// Calls of the output and the requests asked for preview; in an object, so no
        /// binding hangs on the log.
        readonly property var log: ({ calls: [], previews: [], shown: [], handed: [], error: "", refuse: false,
                                      exist: [], pages: 5 })

        function clearStatus() { status = "" }
        function pageLinesJson() {
            return JSON.stringify(Object.assign({
                top_left: "", top_center: "", top_right: "{seite}.", bottom_left: "",
                bottom_center: "", bottom_right: "", first_page: false,
                placeholders: [{ name: "title", token: "{titel}" }, { name: "page", token: "{seite}" }]
            }, lines))
        }
        function sidesFigures() { return JSON.stringify(figures) }
        function recipientList() { return JSON.stringify(team) }
        function versionsJson() { return JSON.stringify({ versions: locked, next: null }) }
        function highlightColors() { return JSON.stringify(["#ffee00", "#00eeff"]) }
        // The book has scenes 1 to 9 only.
        function previewScript(json, shown) {
            const request = JSON.parse(json)
            log.previews.push(request)
            log.shown.push(shown)
            let error = log.error
            if (request.scope === "scenes" && !/^[1-9]$/.test(request.selection)) {
                error = "Nicht im Buch: " + request.selection
            }
            return JSON.stringify({ error: error, pages: log.pages, page: Math.max(0, shown) })
        }
        function previewPage(index) {
            log.handed.push(index)
            return JSON.stringify({ fontPt: 12, ascentPt: 10, pages: [{ width: 595, height: 842, watermark: null, boxes: [],
                texts: [{ x: 70, y: 70, bold: false, italic: false, underline: false, text: "Seite " + index, shaded: false }] }] })
        }
        function printTarget(json) {
            const names = JSON.parse(json).recipients
            return JSON.stringify({ count: Math.max(1, names.length),
                url: names.length === 1 ? "file:///work/Wartburg - " + names[0] + ".pdf" : "file:///work/Wartburg.pdf" })
        }
        function exportScript(json, path) {
            log.calls.push(["exportScript", JSON.parse(json), path])
            status = log.refuse ? "Nicht geschrieben" : ""
            return !log.refuse
        }
        function exportScriptFolder(json, folder, existing) {
            log.calls.push(["exportScriptFolder", JSON.parse(json), folder, existing])
            const exist = existing === "keep" ? log.exist : []
            status = log.refuse ? "Nicht geschrieben" : ""
            return JSON.stringify({ done: exist.length === 0 && !log.refuse, exist: exist })
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptPdfDialog {
            texts: de
            controller: fake
            papers: [{ id: "a4", label: "A4" }, { id: "letter", label: "Letter" }]
            projectPaper: "letter"
            versions: 1
        }
    }

    function init() {
        width = 1000
        height = 700
        fake.status = ""
        fake.lines = ({})
        fake.figures = [{ name: "Anna", replies: 4 }, { name: "Bert", replies: 2 }, { name: "Cleo", replies: 1 }]
        fake.team = [{ name: "Dora", note: "Anna" }, { name: "Emil", note: "Regie" }]
        fake.locked = [{ name: "Drehfassung", hasPages: true }]
        fake.log.calls = []
        fake.log.previews = []
        fake.log.shown = []
        fake.log.handed = []
        fake.log.error = ""
        fake.log.refuse = false
        fake.log.exist = []
        fake.log.pages = 5
    }

    function make() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        verify(dialog)
        return dialog
    }

    function opened() {
        const dialog = make()
        dialog.request()
        tryCompare(dialog, "opened", true)
        tryVerify(() => fake.log.previews.length > 0)
        return dialog
    }

    function part(dialog, name) {
        const found = findChild(dialog.contentItem, name)
        verify(found, name)
        return found
    }

    function last() {
        return fake.log.previews[fake.log.previews.length - 1]
    }

    function tick(dialog, list, row) {
        const box = part(dialog, list)
        const check = findChild(box, "tick." + row)
        verify(check)
        check.toggle()
        check.toggled()
    }

    function turn(dialog, name) {
        const toggle = part(dialog, name)
        toggle.toggle()
        toggle.toggled()
    }

    function type(dialog, name, text) {
        const field = part(dialog, name)
        field.text = text
        field.textEdited()
    }

    function test_it_starts_from_the_project_and_writes_nothing_yet() {
        const dialog = opened()

        compare(dialog.title, "Drehbuch ausgeben")
        compare(part(dialog, "paper").currentIndex, 1)
        compare(last().paper, "letter")
        compare(last().numbers, true)
        compare(last().revisions, true)
        compare(last().strip, false)
        compare(last().scope, "book")
        compare(last().highlight, [])
        compare(last().recipients, [])
        compare(last().lines, null)
        compare(fake.log.shown[0], -1)
        compare(fake.log.calls, [])
        compare(dialog.acceptEnabled, true)
    }

    function test_every_setting_changes_the_preview_request_data() {
        return [
            { tag: "paper", act: d => part(d, "paper").activated(0), field: "paper", want: "a4" },
            { tag: "scope", act: d => part(d, "scope").activated(3), field: "selection", want: "Anna" },
            { tag: "selection", act: d => { part(d, "scope").activated(1); type(d, "selection", "3") }, field: "selection", want: "3" },
            { tag: "figure", act: d => { part(d, "scope").activated(3); part(d, "figure").activated(1) }, field: "selection", want: "Bert" },
            { tag: "numbers", act: d => turn(d, "numbers"), field: "numbers", want: false },
            { tag: "revisions", act: d => turn(d, "revisions"), field: "revisions", want: false },
            { tag: "strip", act: d => turn(d, "strip"), field: "strip", want: true },
            { tag: "head", act: d => part(d, "top_left").text = "Entwurf", field: "lines.top_left", want: "Entwurf" },
            { tag: "first page", act: d => turn(d, "firstPage"), field: "lines.first_page", want: true },
            { tag: "highlight", act: d => tick(d, "highlight", 1), field: "highlight", want: ["Bert"] },
            { tag: "recipient", act: d => { turn(d, "watermarked"); tick(d, "recipients", 1) }, field: "recipients", want: ["Emil"] },
            { tag: "other names", act: d => { turn(d, "watermarked"); type(d, "others", "Fritz, Gerda") }, field: "recipients", want: ["Fritz", "Gerda"] }
        ]
    }

    function test_every_setting_changes_the_preview_request(data) {
        const dialog = opened()
        const value = () => data.field.split(".").reduce((o, k) => o === null || o === undefined ? o : o[k], last())

        data.act(dialog)

        tryVerify(() => JSON.stringify(value()) === JSON.stringify(data.want))
        compare(dialog.acceptEnabled, true)
    }

    function test_typing_waits_for_a_pause() {
        const dialog = opened()
        part(dialog, "scope").activated(1)
        const field = part(dialog, "selection")
        wait(10)
        fake.log.previews = []

        for (const text of ["1", "1,", "1, 2"]) {
            field.text = text
            field.textEdited()
            compare(dialog.acceptEnabled, false)
        }
        compare(fake.log.previews.length, 0)

        tryVerify(() => fake.log.previews.length > 0)
        compare(fake.log.previews.map(r => r.selection), ["1, 2"])
    }

    // K-12: what the book lacks keeps the last pages, pale, and says why.
    function test_a_refused_scope_keeps_the_pages_pale() {
        const dialog = opened()
        const preview = part(dialog, "preview")
        compare(preview.pages, 5)

        part(dialog, "scope").activated(1)
        type(dialog, "selection", "12")

        tryCompare(preview, "stale", true)
        compare(preview.pages, 5)
        tryCompare(part(dialog, "partError"), "visible", true)
        compare(part(dialog, "partError").text, "Nicht im Buch: 12")
        compare(dialog.acceptEnabled, false)
    }

    function test_the_page_turns_by_click_and_key() {
        const dialog = opened()
        const preview = part(dialog, "preview")
        const number = part(dialog, "pageNumber")
        compare(number.text, "Seite 1 von 5")
        fake.log.handed = []

        mouseClick(part(dialog, "next"))
        compare(number.text, "Seite 2 von 5")
        preview.forceActiveFocus()
        keyClick(Qt.Key_Right)
        keyClick(Qt.Key_PageDown)
        compare(number.text, "Seite 4 von 5")
        keyClick(Qt.Key_End)
        keyClick(Qt.Key_Right)
        compare(number.text, "Seite 5 von 5")
        keyClick(Qt.Key_Home)
        keyClick(Qt.Key_Left)
        compare(number.text, "Seite 1 von 5")
        // One page at a time, and only when it changes.
        compare(fake.log.handed, [1, 2, 3, 4, 0])
    }

    function test_the_whole_page_shows() {
        const dialog = opened()
        const sheet = part(dialog, "sheet")
        tryVerify(() => sheet.itemAtIndex(0) !== null)

        verify(sheet.itemAtIndex(0).height <= sheet.height)
        verify(sheet.itemAtIndex(0).width <= sheet.width)
    }

    function test_another_scope_starts_at_the_first_page_a_switch_stays() {
        const dialog = opened()
        const preview = part(dialog, "preview")
        preview.goTo(3)

        turn(dialog, "numbers")
        tryVerify(() => fake.log.previews.length > 1)
        compare(fake.log.shown[fake.log.shown.length - 1], 3)

        part(dialog, "scope").activated(2)
        tryVerify(() => last().scope === "pages")
        compare(fake.log.shown[fake.log.shown.length - 1], -1)
    }

    function test_colours_go_by_the_order_of_ticking() {
        const dialog = opened()

        tick(dialog, "highlight", 2)
        tick(dialog, "highlight", 0)
        tick(dialog, "highlight", 1)

        compare(dialog.choices.highlight, ["Cleo", "Anna", "Bert"])
        const swatch = row => findChild(part(dialog, "highlight"), "swatch." + row)
        compare(String(swatch(2).swatchColor), "#ffee00")
        compare(String(swatch(0).swatchColor), "#00eeff")
        compare(String(swatch(1).swatchColor), "#ffee00")
    }

    function test_sides_tick_no_figure_to_highlight() {
        const dialog = opened()

        part(dialog, "scope").activated(3)

        compare(dialog.choices.selection, "Anna")
        compare(dialog.choices.highlight, [])
        verify(!part(dialog, "pageLines").visible)
        verify(!part(dialog, "revisions").visible)
        verify(!part(dialog, "strip").visible)
        verify(part(dialog, "numbers").visible)
    }

    // K-52: without a version with pages the strip is off, and the dialog says why.
    function test_the_strip_needs_a_version_with_pages_data() {
        return [
            { tag: "none", locked: [], reason: de.t("script.stripNoVersion") },
            { tag: "no pages", locked: [{ name: "Alt", hasPages: false }],
              reason: de.t("error.noVersionPages", { name: "Alt" }) }
        ]
    }

    function test_the_strip_needs_a_version_with_pages(data) {
        const dialog = opened()
        turn(dialog, "strip")
        tryVerify(() => last().strip === true)

        fake.locked = data.locked
        fake.editRevision++

        tryVerify(() => last().strip === false)
        const toggle = part(dialog, "strip")
        verify(!toggle.enabled)
        verify(!toggle.checked)
        compare(part(dialog, "stripReason").text, data.reason)
        verify(part(dialog, "stripReason").visible)

        // The choice comes back with a version that has pages.
        fake.locked = [{ name: "Neu", hasPages: true }]
        fake.editRevision++

        tryVerify(() => last().strip === true)
        verify(toggle.enabled && toggle.checked)
        verify(!part(dialog, "stripReason").visible)
    }

    function test_the_changed_pages_can_have_the_strip() {
        const dialog = opened()

        part(dialog, "scope").activated(4)

        verify(part(dialog, "strip").visible)
        verify(!part(dialog, "revisions").visible)
    }

    function test_a_watermark_needs_a_name() {
        const dialog = opened()

        turn(dialog, "watermarked")

        compare(dialog.acceptEnabled, false)
        // The pages stay current meanwhile.
        verify(!part(dialog, "preview").stale)
        verify(part(dialog, "partError").visible)
        compare(part(dialog, "partError").text, "Kein Empfänger: Die Liste hat keinen Namen.")
    }

    function test_one_recipient_goes_to_a_named_file() {
        const dialog = opened()
        turn(dialog, "watermarked")
        tick(dialog, "recipients", 0)

        dialog.accept()

        const files = findChild(dialog, "files")
        compare(String(files.currentFile), "file:///work/Wartburg - Dora.pdf")
        files.close()
        dialog.save("file:///work/D.pdf")
        compare(fake.log.calls.length, 1)
        compare(fake.log.calls[0][0], "exportScript")
        compare(fake.log.calls[0][1].recipients, ["Dora"])
    }

    function test_several_recipients_go_to_a_folder_and_files_there_are_asked_for() {
        const dialog = opened()
        turn(dialog, "watermarked")
        tick(dialog, "recipients", 0)
        tick(dialog, "recipients", 1)
        fake.log.exist = ["Wartburg - Dora.pdf"]
        dialog.close()

        dialog.saveFolder("file:///work", "keep")

        const ask = findChild(dialog, "overwrite")
        tryCompare(ask, "opened", true)
        verify(findChild(ask.contentItem, "overwriteText").text.includes("Wartburg - Dora.pdf"))
        compare(fake.log.calls.length, 1)

        ask.accept()
        compare(fake.log.calls[1].slice(2), ["file:///work", "overwrite"])
    }

    function test_refusing_to_overwrite_goes_back_and_writes_nothing() {
        const dialog = opened()
        fake.log.exist = ["Wartburg - Dora.pdf"]
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.saveFolder("file:///work", "keep")
        const ask = findChild(dialog, "overwrite")
        tryCompare(ask, "opened", true)
        ask.reject()

        tryCompare(dialog, "opened", true)
        compare(fake.log.calls.length, 1)
    }

    function test_a_refused_output_comes_back_with_the_reason() {
        const dialog = opened()
        fake.log.refuse = true
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.save("file:///work/A.pdf")

        tryCompare(dialog, "opened", true)
        compare(part(dialog, "error").text, "Nicht geschrieben")
        verify(part(dialog, "error").visible)
    }

    // The choices stay until the program ends; paper and head and foot are the project's.
    function test_choices_stay_paper_and_lines_start_from_the_project() {
        const dialog = opened()
        turn(dialog, "numbers")
        tick(dialog, "highlight", 0)
        part(dialog, "paper").select(0)
        part(dialog, "top_left").text = "weg"
        dialog.close()
        tryCompare(dialog, "opened", false)

        fake.lines = ({ top_left: "neu" })
        dialog.request()
        tryCompare(dialog, "opened", true)

        compare(dialog.choices.isOn("numbers"), false)
        compare(dialog.choices.highlight, ["Anna"])
        compare(dialog.choices.paper, "letter")
        compare(part(dialog, "top_left").text, "neu")
        compare(dialog.changedLines(), null)
    }

    function test_cancelling_writes_nothing() {
        const dialog = opened()
        part(dialog, "top_left").text = "Entwurf"

        keyClick(Qt.Key_Escape)

        tryCompare(dialog, "opened", false)
        compare(fake.log.calls, [])
    }

    function test_the_figures_follow_the_book() {
        const dialog = opened()
        tick(dialog, "highlight", 0)

        fake.figures = [{ name: "Bert", replies: 5 }]
        fake.editRevision++

        compare(dialog.choices.highlight, [])
        tryCompare(part(dialog, "highlight"), "rows", [{ name: "Bert", text: "Bert (5)" }])
    }

    function test_nothing_is_laid_out_while_closed() {
        const dialog = opened()
        dialog.close()
        tryCompare(dialog, "visible", false)
        const before = fake.log.previews.length

        fake.editRevision++
        wait(20)

        compare(fake.log.previews.length, before)
    }

    // K-38: the menu inserts where the cursor stands, in place of a selection.
    function test_a_placeholder_goes_in_at_the_cursor() {
        const dialog = opened()
        const field = part(dialog, "top_left")
        const button = part(dialog, "top_left_insert")
        compare(field.Accessible.name, "Kopfzeile Links")
        compare(button.Accessible.name, "Platzhalter einfügen: Kopfzeile Links")
        field.text = "ab"
        field.cursorPosition = 1

        button.clicked()
        const menu = findChild(part(dialog, "pageLines"), "placeholders")
        tryCompare(menu, "opened", true)
        menu.itemAt(0).triggered()

        compare(field.text, "a{titel}b")
        menu.close()
    }

    function test_a_narrow_window_shows_one_side_at_a_time() {
        width = 640
        height = 420
        const dialog = opened()
        tryCompare(dialog, "narrow", true)
        const settings = part(dialog, "settings")
        const preview = part(dialog, "preview")
        verify(part(dialog, "tabs").visible)
        verify(settings.visible && !preview.visible)

        part(dialog, "tabs").currentIndex = 1

        verify(!settings.visible && preview.visible)
    }

    function test_a_wide_window_shows_both() {
        const dialog = opened()

        compare(dialog.narrow, false)
        verify(!part(dialog, "tabs").visible)
        verify(part(dialog, "settings").visible && part(dialog, "preview").visible)
    }

    // A project switched while the dialog was closed: its pages must not show in the next one.
    function test_opening_shows_no_page_of_before() {
        const dialog = opened()
        const preview = part(dialog, "preview")
        compare(preview.pages, 5)
        dialog.close()
        tryCompare(dialog, "visible", false)

        fake.log.error = "Kein Drehbuch"
        dialog.request()
        tryCompare(dialog, "opened", true)
        tryCompare(preview, "stale", true)

        compare(preview.pages, 0)
        compare(part(dialog, "pageNumber").text, "")
        compare(part(dialog, "sheet").count, 0)
    }

    // Many files there: the list scrolls, the buttons stay in the window.
    function test_many_files_to_overwrite_scroll_above_the_buttons() {
        width = 720
        height = 468
        const dialog = opened()
        fake.log.exist = Array.from({ length: 40 }, (_, i) => "Wartburg - Komparsin " + i + ".pdf")
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.saveFolder("file:///work", "keep")
        const ask = findChild(dialog, "overwrite")
        tryCompare(ask, "opened", true)

        const list = findChild(ask.contentItem, "overwriteList")
        verify(list)
        tryVerify(() => list.scrollable)
        const footer = ask.footer
        tryVerify(() => footer.mapToItem(null, 0, footer.height).y <= height)
        verify(list.mapToItem(null, 0, list.height).y <= footer.mapToItem(null, 0, 0).y)
    }

    function test_the_controls_have_names_and_roles() {
        const dialog = opened()

        compare(part(dialog, "tabs").Accessible.name, "Ansicht")
        compare(part(dialog, "tabs").Accessible.role, Accessible.Grouping)
        compare(part(dialog, "preview").Accessible.role, Accessible.Graphic)
        compare(part(dialog, "highlight").Accessible.role, Accessible.List)
        compare(part(dialog, "recipients").Accessible.role, Accessible.List)
        verify(part(dialog, "recipients").Accessible.name !== "")
    }

    // At the smallest height the messages keep their height and the settings scroll.
    function test_the_messages_are_not_squeezed_at_the_smallest_height() {
        width = 720
        height = 468
        const dialog = opened()
        fake.status = "Die Datei konnte nicht geschrieben werden, weil der Ordner fehlt."
        turn(dialog, "watermarked")
        const settings = part(dialog, "settings")

        for (const name of ["error", "partError"]) {
            const message = part(dialog, name)
            tryCompare(message, "visible", true)
            tryVerify(() => message.height >= message.implicitHeight && message.height > 20)
        }
        verify(settings.scrollable)
        verify(dialog.height <= height)
    }

    // Tab reaches a field below the edge and the settings follow.
    function test_the_settings_follow_the_keyboard() {
        width = 720
        height = 468
        const dialog = opened()
        const settings = part(dialog, "settings")
        const toggle = part(dialog, "watermarked")
        tryVerify(() => settings.scrollable && toggle.mapToItem(settings, 0, 0).y > settings.height)

        toggle.forceActiveFocus(Qt.TabFocusReason)

        tryVerify(() => {
            const y = toggle.mapToItem(settings, 0, 0).y
            return y >= 0 && y + toggle.height <= settings.height
        })
    }
}
