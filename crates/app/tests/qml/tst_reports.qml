import QtQuick
import QtTest
import "../../qml"

// D-78: the reports module. The list of the reports, one that cannot be made now, the table
// of the chosen report, a report of several tables, the empty surface with the session's
// words, the dialogue's character asked for first, and "Save as …" going through the export
// dialog. The cells come from the controller as they are; nothing is worked out in the window.
TestCase {
    id: tc
    name: "Reports"
    width: 1200
    height: 800
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property bool loaded: true
        property string status: ""
        property real duration: 0
        property var calls: []
        property var figures: [{ id: "anna", name: "ANNA", replies: 3 }]
        signal switched()
        // What `reportTables` answers for a report, by id; the session's words for a failure.
        property var answers: ({})
        property var rows: [
            { id: "szenen", key: "report.szenen" }, { id: "statistik", key: "report.statistik" },
            { id: "dialog", key: "report.dialog" }, { id: "auszug", key: "report.auszug" },
            { id: "revisionen", key: "report.revisionen" }
        ]
        property string folder: "/projekte/a"
        property string projectJson: JSON.stringify({
            folder: { path: folder },
            reports_ready: ["szenen", "statistik", "dialog", "auszug"],
            report_formats: ["pdf", "csv", "ods", "xlsx"]
        })

        function call(name, args) {
            calls.push([name].concat(args))
            return true
        }
        function clearStatus() {}
        function reportList() { return JSON.stringify(rows) }
        function reportTables(report, figure) {
            call("reportTables", [report, figure])
            return JSON.stringify(answers[report] || { error: "Keine Szenen im Buch" })
        }
        function dialogueFigures() { return JSON.stringify(figures) }
        function reportFile(report) { return "file:///work/" + report + ".pdf" }
        function exportReport(report, format, path) { return call("exportReport", [report, format, path]) }
        function exportDialogue(figure, format, path) { return call("exportDialogue", [figure, format, path]) }
    }

    TestTexts { id: de; language: "de" }

    readonly property var scenes: ({
        tables: [{
            title: "Szenen",
            head: ["Nummer", "Kopf", "Länge (Seiten)"],
            rows: [["14", "INT. WACHRAUM – NACHT", "1/8"], ["23", "EXT. HAFEN – NACHT", "2/8"]]
        }]
    })
    readonly property var statistics: ({
        tables: [
            { title: "Gesamtlänge", head: ["Seiten", "Minuten (geschätzt)"], rows: [["1", "1 Min."]] },
            { title: "Figuren", head: ["Figur", "Repliken"], rows: [["ANNA", "3"], ["BOB", "2"]] }
        ]
    })
    readonly property var dialogue: ({
        tables: [{ title: "Dialog ANNA", head: ["Szene", "Text"], rows: [["14", "Hallo."]] }]
    })

    Component {
        id: spyComponent
        SignalSpy {}
    }

    Component {
        id: viewComponent
        ReportsView {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
        }
    }

    function init() {
        fake.calls = []
        fake.folder = "/projekte/a"
        fake.figures = [{ id: "anna", name: "ANNA", replies: 3 }]
        fake.answers = ({ szenen: scenes, statistik: statistics, dialog: dialogue })
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        return view
    }

    function row(view, id) {
        const found = findChild(view, "report." + id)
        verify(found, id)
        return found
    }

    // The texts of every row of the tables shown, cells joined by a bar.
    function cellsOf(view) {
        const out = []
        const list = findChild(view, "reportLines")
        tryVerify(() => list.height > 0)
        for (let i = 0; i < list.count; i++) {
            list.positionViewAtIndex(i, ListView.Beginning)
            tryVerify(() => list.itemAtIndex(i) !== null)
            const item = list.itemAtIndex(i)
            const line = item && item.item
            if (line && line.objectName === "reportRow") {
                out.push(Array.from(line.children[0].children).filter(c => c.text !== undefined).map(c => c.text).join("|"))
            }
        }
        return out
    }

    function test_the_list_has_every_report_in_the_menus_order() {
        const view = make()

        compare(view.reports.map(r => r.id), ["szenen", "statistik", "dialog", "auszug", "revisionen"])
        for (const r of fake.rows) {
            compare(row(view, r.id).text, de.t(r.key))
        }
        compare(view.report, "")
        verify(findChild(view, "reportEmpty").visible)
        compare(findChild(view, "reportEmpty").title, de.t("report.viewPick"))
    }

    // Revisions needs a locked version: it is greyed with the reason, and a click does nothing.
    function test_a_report_that_cannot_be_made_is_locked_with_its_reason() {
        const view = make()
        const locked = row(view, "revisionen")

        verify(!locked.enabled)
        compare(locked.disabledReason, de.t("report.reason.revisionen"))
        verify(row(view, "szenen").enabled)
        mouseClick(locked)

        compare(view.report, "")
        compare(fake.calls, [])
    }

    function test_a_chosen_report_shows_its_table() {
        const view = make()

        mouseClick(row(view, "szenen"))

        compare(fake.calls, [["reportTables", "szenen", ""]])
        compare(view.report, "szenen")
        verify(row(view, "szenen").selected)
        verify(!findChild(view, "reportEmpty").visible)
        compare(findChild(view, "reportName").text, de.t("report.szenen"))
        const list = findChild(view, "reportLines")
        // Title, head and the two rows.
        compare(list.count, 4)
        compare(cellsOf(view), ["14|INT. WACHRAUM – NACHT|1/8", "23|EXT. HAFEN – NACHT|2/8"])
    }

    function test_a_report_of_several_tables_shows_them_one_under_the_other() {
        const view = make()

        mouseClick(row(view, "statistik"))

        const list = findChild(view, "reportLines")
        // Two tables: a title, a head and the rows of each.
        compare(list.count, 3 + 4)
        compare(view.tables.map(t => t.title), ["Gesamtlänge", "Figuren"])
        compare(cellsOf(view), ["1|1 Min.", "ANNA|3", "BOB|2"])
    }

    // "Keine Szenen im Buch": no table, the session's words on the empty surface, nothing to save.
    function test_a_failed_report_is_an_empty_surface_with_the_sessions_words() {
        const view = make()
        fake.answers = ({ szenen: { error: "Keine Szenen im Buch" } })

        mouseClick(row(view, "szenen"))

        const empty = findChild(view, "reportEmpty")
        verify(empty.visible)
        compare(empty.text, "Keine Szenen im Buch")
        compare(empty.title, de.t("report.szenen"))
        verify(!findChild(view, "reportTables").visible)
        verify(!findChild(view, "saveAs").enabled)
    }

    function test_a_report_without_rows_says_so() {
        const view = make()
        fake.answers = ({ szenen: { tables: [{ title: "Szenen", head: ["Nummer"], rows: [] }] } })

        mouseClick(row(view, "szenen"))

        compare(findChild(view, "reportEmpty").text, de.t("report.viewNoRows"))
    }

    // The extract has a section for each scene, also one without an element, as the PDF a page.
    function test_the_extract_shows_a_scene_without_elements() {
        const view = make()
        fake.answers = ({ auszug: { tables: [{ title: "14  INT. WACHRAUM", head: ["Kategorie", "Element"], rows: [] }] } })

        view.pick("auszug")

        verify(!findChild(view, "reportEmpty").visible)
        verify(findChild(view, "reportTables").visible)
    }

    // Another project, also from an open one: the old table is gone and nothing of it can be saved.
    function test_another_project_empties_the_view() {
        const view = make()
        mouseClick(row(view, "statistik"))
        verify(view.tables.length > 0)

        fake.folder = "/projekte/b"
        fake.switched()

        compare(view.report, "")
        compare(view.tables.length, 0)
        verify(findChild(view, "reportEmpty").visible)
        verify(!findChild(view, "reportTables").visible)
        verify(!findChild(view, "saveAs").visible)
    }

    // Another scene or plan, undo: the same project, the choice stays and is made again.
    function test_a_switch_within_the_project_keeps_the_choice() {
        const view = make()
        mouseClick(row(view, "statistik"))
        fake.calls = []

        fake.switched()

        compare(view.report, "statistik")
        compare(view.tables.length, 2)
        verify(findChild(view, "reportTables").visible)
        compare(fake.calls, [["reportTables", "statistik", ""]])
    }

    // The empty surface of a failed report leads on to the screenplay.
    function test_a_failed_report_offers_the_screenplay() {
        const view = make()
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "screenplayRequested" })
        fake.answers = ({ szenen: { error: "Keine Szenen im Buch" } })
        mouseClick(row(view, "szenen"))

        const open = findChild(view, "openScreenplay")
        verify(open.visible)
        compare(open.text, de.t("script.open"))
        mouseClick(open)

        compare(spy.count, 1)
        // A report that worked has nothing to go on with.
        fake.answers = ({ szenen: scenes })
        mouseClick(row(view, "szenen"))
        verify(!findChild(view, "openScreenplay").visible)
    }

    // The dialogue of a book without a reply: the surface says so, not only the status line.
    function test_a_dialogue_without_replies_is_an_empty_surface() {
        const view = make()
        fake.figures = []

        mouseClick(row(view, "dialog"))

        const empty = findChild(view, "reportEmpty")
        verify(empty.visible)
        compare(empty.text, de.t("error.noReplies"))
        compare(empty.title, de.t("report.dialog"))
        verify(!findChild(view, "saveAs").enabled)
    }

    // Back in the module after "nobody to choose": the same words, not a character not found.
    function test_the_empty_dialogue_stays_when_the_module_is_shown_again() {
        const view = make()
        fake.figures = []
        mouseClick(row(view, "dialog"))
        fake.calls = []

        view.visible = false
        view.visible = true

        compare(findChild(view, "reportEmpty").text, de.t("error.noReplies"))
        compare(fake.calls, [])
    }

    // The table takes the focus with Tab and scrolls with the arrows and Page up and down.
    function test_the_table_scrolls_with_the_keyboard() {
        const view = make()
        const long = []
        for (let i = 0; i < 80; i++) {
            long.push([String(i), "Zeile " + i, "1/8"])
        }
        fake.answers = ({ szenen: { tables: [{ title: "Szenen", head: ["Nummer", "Kopf", "Länge"], rows: long }] } })
        mouseClick(row(view, "szenen"))
        const list = findChild(view, "reportLines")
        tryVerify(() => list.contentHeight > list.height)
        verify(list.activeFocusOnTab)
        list.forceActiveFocus()
        verify(list.activeFocus)
        const top = list.contentY

        keyClick(Qt.Key_Down)
        verify(list.contentY > top)
        const line = list.contentY
        keyClick(Qt.Key_PageDown)
        verify(list.contentY > line + list.height / 2)
        keyClick(Qt.Key_End)
        compare(list.contentY, list.originY + list.contentHeight - list.height)
        keyClick(Qt.Key_PageUp)
        verify(list.contentY < list.originY + list.contentHeight - list.height)
        keyClick(Qt.Key_Home)
        compare(list.contentY, list.originY)
    }

    // The dialogue asks for the character (the dialog of the menu) and shows it afterwards.
    function test_the_dialogue_asks_for_its_character_first() {
        const view = make()
        const dialog = findChild(view, "reportDialog")

        mouseClick(row(view, "dialog"))

        tryCompare(dialog, "opened", true)
        compare(view.report, "")
        compare(fake.calls, [])
        dialog.accept()

        tryCompare(view, "report", "dialog")
        compare(view.figure, "anna")
        compare(fake.calls, [["reportTables", "dialog", "anna"]])
        compare(cellsOf(view), ["14|Hallo."])
    }

    // Last: the file dialog it opens is the platform's and takes the window's focus.
    function test_writing_through_the_export_dialog() {
        const view = make()
        const dialog = findChild(view, "reportDialog")
        mouseClick(row(view, "szenen"))

        mouseClick(findChild(view, "saveAs"))

        compare(dialog.report, "szenen")
        dialog.save("file:///work/Szenen.CSV")
        compare(fake.calls.slice(1), [["exportReport", "szenen", "csv", "file:///work/Szenen.CSV"]])

        // The dialogue's character is known: no second question, the file only.
        fake.calls = []
        view.report = "dialog"
        view.figure = "anna"
        view.refresh()
        mouseClick(findChild(view, "saveAs"))
        verify(!dialog.opened)
        dialog.save("file:///work/Dialog.xlsx")
        compare(fake.calls.slice(1), [["exportDialogue", "anna", "xlsx", "file:///work/Dialog.xlsx"]])
    }
}
