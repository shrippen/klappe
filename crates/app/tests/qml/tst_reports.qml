import QtQuick
import QtTest
import "../../qml"

// D-78: the reports module. The list of the reports, one that cannot be made now, the table
// of the chosen report, a report of several tables, the empty surface with the session's
// words, the dialogue's character asked for first, and "Save as …" going through the export
// dialog. The cells come from the controller as they are; nothing is worked out in the window.
// Also: sort, filter, a row with a scene, and the new calculation after a change.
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
        property string scriptText: ""
        signal switched()
        signal projectOpened()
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
    // Numbers as text sort differently from their keys: the session's keys decide.
    readonly property var numbered: ({
        tables: [{
            title: "Szenen",
            head: ["Nummer", "Kopf"],
            rows: [["12A", "INT. SAAL"], ["2", "EXT. HOF"], ["100", "INT. KELLER"], ["7", "EXT. HAFEN"]],
            keys: [["0012a", "int. saal"], ["0002", "ext. hof"], ["0100", "int. keller"], ["0007", "ext. hafen"]],
            scenes: ["s12a", "s2", "", "s7"]
        }]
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
        fake.scriptText = ""
        fake.figures = [{ id: "anna", name: "ANNA", replies: 3 }]
        fake.answers = ({ szenen: scenes, statistik: statistics, dialog: dialogue })
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        return view
    }

    // Chooses the report in the list and waits for the window to lay out what it shows: the
    // filter and the table come with it, and a click must land on what is there.
    function show(view, id) {
        mouseClick(row(view, id))
        waitForRendering(view)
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

        show(view, "szenen")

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

        show(view, "statistik")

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

        show(view, "szenen")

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

        show(view, "szenen")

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
        show(view, "statistik")
        verify(view.tables.length > 0)

        fake.folder = "/projekte/b"
        fake.projectOpened()

        compare(view.report, "")
        compare(view.tables.length, 0)
        verify(findChild(view, "reportEmpty").visible)
        verify(!findChild(view, "reportTables").visible)
        verify(!findChild(view, "saveAs").visible)
    }

    // Another scene or plan, undo: the same project, the choice stays and is made again.
    function test_a_switch_within_the_project_keeps_the_choice() {
        const view = make()
        show(view, "statistik")
        fake.calls = []

        fake.switched()
        wait(view.pauseMs * 2)

        compare(view.report, "statistik")
        compare(view.tables.length, 2)
        verify(findChild(view, "reportTables").visible)
        compare(fake.calls, [["reportTables", "statistik", ""]])
    }

    // The controller says `switched` twice for one scene chosen (the view and the choice): the
    // report is made once, after a short pause.
    function test_a_burst_of_changes_makes_the_report_once() {
        const view = make()
        show(view, "statistik")
        fake.calls = []

        fake.switched()
        fake.switched()
        wait(view.pauseMs * 2)

        compare(fake.calls, [["reportTables", "statistik", ""]])
    }

    // The folder is renamed or moved: the same project, the choice and the table stay.
    function test_renaming_the_folder_keeps_the_choice() {
        const view = make()
        show(view, "statistik")

        fake.folder = "/projekte/a-neu"

        compare(view.report, "statistik")
        compare(view.tables.length, 2)
        verify(findChild(view, "reportTables").visible)
        verify(findChild(view, "saveAs").visible)
    }

    // The numbers of the rows of the first table shown, as the cells give them (first column).
    function firstColumn(view) {
        return cellsOf(view).map(c => c.split("|")[0])
    }

    function head(view, column) {
        tryVerify(() => findChild(view, "sort." + column) !== null)

        return findChild(view, "sort." + column)
    }

    // Sorting is by the session's keys, not the text: 2, 7, 12A, 100 and not 100, 12A, 2, 7. Click
    // one: up; click again: down; a third time: as the file has it.
    function test_a_head_sorts_in_three_steps() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")
        compare(firstColumn(view), ["12A", "2", "100", "7"])

        mouseClick(head(view, 0))
        compare(firstColumn(view), ["2", "7", "12A", "100"])
        verify(head(view, 0).sorted)
        compare(head(view, 0).Accessible.description, de.t("report.sortUp"))

        mouseClick(head(view, 0))
        compare(firstColumn(view), ["100", "12A", "7", "2"])
        compare(head(view, 0).Accessible.description, de.t("report.sortDown"))

        mouseClick(head(view, 0))
        compare(firstColumn(view), ["12A", "2", "100", "7"])
        verify(!head(view, 0).sorted)

        mouseClick(head(view, 1))
        compare(firstColumn(view), ["7", "2", "100", "12A"])
        mouseClick(head(view, 0))
        compare(firstColumn(view), ["2", "7", "12A", "100"])
    }

    // The head is a button of the keyboard: Tab reaches it, Enter and Space sort.
    function test_a_head_sorts_with_the_keyboard() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")
        const first = head(view, 0)
        verify(first.activeFocusOnTab)
        compare(first.Accessible.role, Accessible.Button)
        compare(first.Accessible.name, de.t("report.sortBy", { column: "Nummer" }))

        first.forceActiveFocus()
        keyClick(Qt.Key_Return)
        compare(firstColumn(view), ["2", "7", "12A", "100"])
        // The head stays where it is, with the focus: the next key goes on from it.
        verify(head(view, 0).activeFocus)
        keyClick(Qt.Key_Space)
        compare(firstColumn(view), ["100", "12A", "7", "2"])
        keyClick(Qt.Key_Enter)
        compare(firstColumn(view), ["12A", "2", "100", "7"])
    }

    // Each table of a report has its own order; a new report starts as the file has it.
    function test_each_table_is_sorted_for_itself_and_a_new_report_starts_over() {
        const view = make()
        fake.answers = ({
            szenen: numbered,
            statistik: { tables: [
                { title: "A", head: ["Figur"], rows: [["BOB"], ["ANNA"]], keys: [["bob"], ["anna"]], scenes: ["", ""] },
                { title: "B", head: ["Figur"], rows: [["ZED"], ["CARL"]], keys: [["zed"], ["carl"]], scenes: ["", ""] }
            ] }
        })
        show(view, "statistik")
        const list = findChild(view, "reportLines")
        // The second table's head is the fifth line (title, head, two rows, title, head).
        tryVerify(() => list.itemAtIndex(5) !== null)
        mouseClick(list.itemAtIndex(1).item.children[1].children[0])

        compare(cellsOf(view), ["ANNA", "BOB", "ZED", "CARL"])

        show(view, "szenen")
        mouseClick(head(view, 0))
        compare(firstColumn(view), ["2", "7", "12A", "100"])
        show(view, "statistik")
        compare(cellsOf(view), ["BOB", "ANNA", "ZED", "CARL"])
    }

    function test_the_filter_keeps_the_rows_with_the_text_in_any_cell() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")
        const field = findChild(view, "reportFilter")
        compare(field.placeholderText, de.t("report.viewFilter"))

        field.text = "hafen"
        compare(cellsOf(view), ["7|EXT. HAFEN"])

        // Upper and lower case alike, and a number in the first column.
        field.text = "INT."
        compare(firstColumn(view), ["12A", "100"])
        field.text = "12a"
        compare(firstColumn(view), ["12A"])
        field.text = ""
        compare(firstColumn(view), ["12A", "2", "100", "7"])
    }

    // The filter holds for every table of the report; one without a match is left out.
    function test_the_filter_holds_for_every_table() {
        const view = make()
        show(view, "statistik")

        findChild(view, "reportFilter").text = "anna"

        compare(cellsOf(view), ["ANNA|3"])
        const list = findChild(view, "reportLines")
        compare(list.count, 3)
        compare(list.itemAtIndex(0).item.text, "Figuren")
    }

    function test_no_match_says_so() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")

        findChild(view, "reportFilter").text = "gibt es nicht"

        tryVerify(() => findChild(view, "reportNoMatch") !== null)
        const none = findChild(view, "reportNoMatch")
        compare(none.text, de.t("report.viewNoMatch"))
        compare(cellsOf(view), [])
        findChild(view, "reportFilter").text = ""
        tryVerify(() => findChild(view, "reportNoMatch") === null)
    }

    // The sort and the filter hold together: the rows that stay are in the order chosen.
    function test_a_sorted_table_can_be_filtered() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")
        mouseClick(head(view, 0))

        findChild(view, "reportFilter").text = "int."

        compare(firstColumn(view), ["12A", "100"])
        mouseClick(head(view, 0))
        compare(firstColumn(view), ["100", "12A"])
    }

    function lineOf(view, first) {
        const list = findChild(view, "reportLines")
        for (let i = 0; i < list.count; i++) {
            list.positionViewAtIndex(i, ListView.Beginning)
            tryVerify(() => list.itemAtIndex(i) !== null)
            const item = list.itemAtIndex(i).item
            if (item.objectName === "reportRow" && item.children[0].children[0].text === first) {
                return item
            }
        }
        return null
    }

    // A double click on a row with a scene asks for it; a row without one does nothing.
    function test_a_double_click_opens_the_scene_of_the_row() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "sceneRequested" })
        show(view, "szenen")

        mouseDoubleClickSequence(lineOf(view, "12A"))
        compare(spy.count, 1)
        compare(spy.signalArguments[0][0], "s12a")

        // "100" has no scene.
        mouseDoubleClickSequence(lineOf(view, "100"))
        compare(spy.count, 1)

        // Sorted, a row still names its own scene.
        mouseClick(head(view, 0))
        mouseDoubleClickSequence(lineOf(view, "7"))
        compare(spy.count, 2)
        compare(spy.signalArguments[spy.count - 1][0], "s7")
    }

    // A click chooses a row; the arrows move it, Enter opens its scene, Esc lets go.
    function test_enter_opens_the_chosen_row() {
        const view = make()
        fake.answers = ({ szenen: numbered })
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "sceneRequested" })
        show(view, "szenen")
        const list = findChild(view, "reportLines")

        // Nothing is chosen: Enter does nothing.
        list.forceActiveFocus()
        keyClick(Qt.Key_Return)
        compare(spy.count, 0)

        mouseClick(lineOf(view, "12A"))
        verify(lineOf(view, "12A").chosen)
        keyClick(Qt.Key_Return)
        compare(spy.count, 1)
        compare(spy.signalArguments[0][0], "s12a")

        keyClick(Qt.Key_Down)
        verify(lineOf(view, "2").chosen)
        keyClick(Qt.Key_Enter)
        compare(spy.count, 2)
        compare(spy.signalArguments[spy.count - 1][0], "s2")

        // A row without a scene: Enter does nothing.
        keyClick(Qt.Key_Down)
        verify(lineOf(view, "100").chosen)
        keyClick(Qt.Key_Return)
        compare(spy.count, 2)

        keyClick(Qt.Key_Escape)
        verify(!lineOf(view, "100").chosen)
        keyClick(Qt.Key_Return)
        compare(spy.count, 2)
        // Space chooses the first row in view.
        keyClick(Qt.Key_Space)
        verify(lineOf(view, "12A").chosen)
    }

    // Book or project changed in view: made again once, a moment after the last change.
    function test_a_change_in_view_makes_the_report_again_once() {
        const view = make()
        show(view, "szenen")
        fake.calls = []

        fake.scriptText = "a"
        fake.scriptText = "ab"
        fake.switched()
        fake.folder = "/projekte/a-neu"
        // Nothing yet: a pause is waited for.
        compare(fake.calls, [])
        wait(view.pauseMs * 2)

        compare(fake.calls, [["reportTables", "szenen", ""]])
        // A second run of changes is a second calculation.
        fake.scriptText = "abc"
        wait(view.pauseMs * 2)
        compare(fake.calls.length, 2)
    }

    // Out of view nothing is made; coming back makes it once.
    function test_a_change_out_of_view_waits_for_the_module() {
        const view = make()
        show(view, "szenen")
        view.visible = false
        fake.calls = []

        fake.scriptText = "a"
        fake.switched()
        wait(view.pauseMs * 2)
        compare(fake.calls, [])

        view.visible = true
        compare(fake.calls, [["reportTables", "szenen", ""]])
        wait(view.pauseMs * 2)
        compare(fake.calls.length, 1)
    }

    function test_a_pending_calculation_is_dropped_when_the_module_leaves() {
        const view = make()
        show(view, "szenen")
        fake.calls = []

        fake.scriptText = "a"
        view.visible = false
        wait(view.pauseMs * 2)

        compare(fake.calls, [])
    }

    // What the person set stays over a new calculation: the sort, the filter, the row chosen and
    // the place in the list.
    function test_sort_filter_and_place_stay_over_a_new_calculation() {
        const view = make()
        const long = []
        const keys = []
        const scenes = []
        for (let i = 0; i < 80; i++) {
            long.push([String(i), "Zeile " + i])
            keys.push([String(1000 - i).padStart(4, "0"), "zeile " + i])
            scenes.push("s" + i)
        }
        fake.answers = ({ szenen: { tables: [{ title: "Szenen", head: ["Nummer", "Kopf"], rows: long, keys: keys, scenes: scenes }] } })
        show(view, "szenen")
        mouseClick(head(view, 0))
        findChild(view, "reportFilter").text = "Zeile"
        const list = findChild(view, "reportLines")
        tryVerify(() => list.contentHeight > list.height)
        mouseClick(lineOf(view, "79"))
        list.forceActiveFocus()
        list.contentY = list.originY + 300
        const place = list.contentY
        fake.calls = []

        // Another row is added.
        const more = JSON.parse(JSON.stringify(fake.answers.szenen))
        more.tables[0].rows.push(["80", "Zeile 80"])
        more.tables[0].keys.push(["0920", "zeile 80"])
        more.tables[0].scenes.push("s80")
        fake.answers = ({ szenen: more })
        fake.switched()
        wait(view.pauseMs * 2)

        compare(fake.calls.length, 1)
        compare(view.tables[0].rows.length, 81)
        compare(findChild(view, "reportFilter").text, "Zeile")
        verify(head(view, 0).sorted)
        compare(list.contentY, place)
        verify(lineOf(view, "79").chosen)
        list.positionViewAtBeginning()
        compare(firstColumn(view)[0], "80")
    }

    // The row chosen is that row, not the place it had: a row before it does not take it over.
    function test_the_chosen_row_stays_the_same_row_over_a_new_calculation() {
        const view = make()
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "sceneRequested" })
        fake.answers = ({ szenen: numbered })
        show(view, "szenen")
        mouseClick(lineOf(view, "2"))
        verify(lineOf(view, "2").chosen)

        const more = JSON.parse(JSON.stringify(numbered))
        more.tables[0].rows.unshift(["1", "INT. NEU"])
        more.tables[0].keys.unshift(["0001", "int. neu"])
        more.tables[0].scenes.unshift("s1")
        fake.answers = ({ szenen: more })
        fake.switched()
        wait(view.pauseMs * 2)

        verify(!lineOf(view, "1").chosen)
        verify(lineOf(view, "2").chosen)
        findChild(view, "reportLines").forceActiveFocus()
        keyClick(Qt.Key_Return)
        compare(spy.count, 1)
        compare(spy.signalArguments[0][0], "s2")

        // The row is gone: no row is chosen, Enter goes nowhere.
        const without = JSON.parse(JSON.stringify(numbered))
        without.tables[0].rows.splice(1, 1)
        without.tables[0].keys.splice(1, 1)
        without.tables[0].scenes.splice(1, 1)
        fake.answers = ({ szenen: without })
        fake.switched()
        wait(view.pauseMs * 2)

        verify(!lineOf(view, "12A").chosen)
        verify(!lineOf(view, "100").chosen)
        keyClick(Qt.Key_Return)
        compare(spy.count, 1)
    }

    // The extract has a table per scene: the sort stays with the scene's table when another scene
    // comes before it.
    function test_a_sort_stays_with_its_table_when_a_table_comes_before_it() {
        const view = make()
        const table = (title, rows) => ({ title: title, head: ["Kategorie", "Element"], rows: rows,
                                          keys: rows.map(r => r.map(c => c.toLowerCase())), scenes: rows.map(r => "") })
        const second = table("2  EXT. HOF", [["Requisit", "Brief"], ["Requisit", "Lampe"]])
        fake.answers = ({ auszug: { tables: [table("1  INT. SAAL", [["Kostüm", "Mantel"]]), second] } })
        view.pick("auszug")
        waitForRendering(view)
        const list = findChild(view, "reportLines")
        tryVerify(() => list.itemAtIndex(4) !== null)
        mouseClick(findChild(list.itemAtIndex(4).item, "sort.1"))
        mouseClick(findChild(list.itemAtIndex(4).item, "sort.1"))
        compare(cellsOf(view), ["Kostüm|Mantel", "Requisit|Lampe", "Requisit|Brief"])

        fake.answers = ({ auszug: { tables: [table("0  INT. NEU", [["Requisit", "Seil"]]),
                                              table("1  INT. SAAL", [["Kostüm", "Mantel"]]), second] } })
        fake.switched()
        wait(view.pauseMs * 2)

        compare(cellsOf(view), ["Requisit|Seil", "Kostüm|Mantel", "Requisit|Lampe", "Requisit|Brief"])
    }

    function test_the_same_answer_leaves_the_table_as_it_is() {
        const view = make()
        show(view, "szenen")
        const shown = view.shown
        fake.calls = []

        fake.switched()
        wait(view.pauseMs * 2)

        compare(fake.calls.length, 1)
        verify(view.shown === shown)
    }

    // The empty surface of a failed report leads on to the screenplay.
    function test_a_failed_report_offers_the_screenplay() {
        const view = make()
        const spy = createTemporaryObject(spyComponent, tc, { target: view, signalName: "screenplayRequested" })
        fake.answers = ({ szenen: { error: "Keine Szenen im Buch" } })
        show(view, "szenen")

        const open = findChild(view, "openScreenplay")
        verify(open.visible)
        compare(open.text, de.t("script.open"))
        mouseClick(open)

        compare(spy.count, 1)
        // A report that worked has nothing to go on with.
        fake.answers = ({ szenen: scenes })
        show(view, "szenen")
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
        show(view, "szenen")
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
        show(view, "szenen")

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
