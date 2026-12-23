import QtQuick
import QtTest
import "../../qml"

// D-78, stage 2: the report tables of the reports module. A click on a head sorts in three
// steps by the session's keys, the filter keeps the rows with the text in a cell, a row with a
// scene opens it (double click, Enter), and the tables are made again after a change: once, a
// moment after it, only in view; sort, filter, chosen row and place stay. The cells come from
// the controller as they are (`ReportsFake`).
TestCase {
    id: tc
    name: "ReportsView"
    width: 1200
    height: 800
    when: windowShown
    visible: true

    ReportsFake { id: fake }

    ReportsFake {
        id: dayFake
        rows: [{ id: "dood", key: "report.dood" }, { id: "dood-orte", key: "report.dood-orte" },
               { id: "dood-elemente", key: "report.dood-elemente" }]
        projectJson: tc.dayReady
    }

    TestTexts { id: de; language: "de" }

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

    readonly property var statistics: ({
        tables: [
            { title: "Gesamtlänge", head: ["Seiten", "Minuten (geschätzt)"], rows: [["1", "1 Min."]] },
            { title: "Figuren", head: ["Figur", "Repliken"], rows: [["ANNA", "3"], ["BOB", "2"]] }
        ]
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
        fake.answers = ({ szenen: numbered, statistik: statistics })
        dayFake.projectJson = dayReady
    }

    readonly property string dayReady: JSON.stringify({
        reports_ready: ["dood", "dood-orte", "dood-elemente"], report_formats: ["pdf"] })

    // N-24: one entry in the list, the switch over the table chooses the rows; blocked cells
    // are grey with a word, a sum stays at the end of a sorted table.
    readonly property var byDay: ({
        tables: [{
            title: "Day out of Days",
            head: ["Rolle", "Tag 1"],
            rows: [["BOB", "SW"], ["ANNA", "H ×"], ["Summe", "2"]],
            keys: [["bob", "sw"], ["anna", "h"], ["summe", "0002"]],
            scenes: ["", "", ""],
            shaded: [[1, 1]],
            foot: 1
        }]
    })

    function test_the_rows_of_a_day_out_of_days_are_switched() {
        dayFake.answers = ({ dood: byDay, "dood-orte": byDay })
        const view = createTemporaryObject(viewComponent, tc, { controller: dayFake })
        verify(view)
        verify(!findChild(view, "report.dood-orte"), "one entry in the list")
        const rows = findChild(view, "dayRows")
        verify(!rows.visible)

        show(view, "dood")
        verify(rows.visible)
        rows.activated(1)

        compare(view.report, "dood-orte")
        compare(rows.currentIndex, 1)
        verify(row(view, "dood").selected)
    }

    function test_blocked_cells_are_grey_and_the_sum_stays_last() {
        fake.answers = ({ szenen: byDay })
        const view = make()
        show(view, "szenen")

        const blocked = lineOf(view, "ANNA").children[0].children[1]
        verify(blocked.background.visible)
        compare(blocked.Accessible.description, de.t("report.blockedCell"))
        verify(!lineOf(view, "BOB").children[0].children[1].background.visible)

        const table = findChild(view, "reportTables")
        table.cycleSort(byDay.tables[0].title + "\u001f1", 0)
        compare(firstColumn(view), ["ANNA", "BOB", "Summe"])
        findChild(view, "reportFilter").text = "bob"
        compare(firstColumn(view), ["BOB", "Summe"])
    }

    // A legend is a table of fixed rows: the filter leaves it, and still says when no row of
    // the report matches.
    function test_the_filter_leaves_the_legend() {
        const legend = { title: "Legende", head: ["Zeichen"], rows: [["SW"], ["H"]],
                         keys: [["sw"], ["h"]], scenes: ["", ""], foot: 2 }
        fake.answers = ({ szenen: { tables: [byDay.tables[0], legend] } })
        const view = make()
        show(view, "szenen")

        findChild(view, "reportFilter").text = "bob"
        compare(firstColumn(view), ["BOB", "Summe", "SW", "H"])
        findChild(view, "reportFilter").text = "niemand"
        compare(firstColumn(view), ["SW", "H"])
        verify(findChild(view, "reportNoMatch"))
    }

    // A report by shooting day without a day sends to the schedule, not to the screenplay.
    function test_a_day_report_without_days_opens_the_schedule() {
        dayFake.answers = ({})
        dayFake.projectJson = JSON.stringify({ reports_ready: [], report_formats: ["pdf"] })
        const view = createTemporaryObject(viewComponent, tc, { controller: dayFake })
        verify(view)
        const spy = createTemporaryObject(spyComponent, tc,
                                          { target: view, signalName: "scheduleRequested" })

        view.pick("dood")
        waitForRendering(view)

        verify(!findChild(view, "openScreenplay").visible)
        mouseClick(findChild(view, "openSchedule"))
        compare(spy.count, 1)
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

    // The numbers of the rows of the first table shown, as the cells give them (first column).
    function firstColumn(view) {
        return cellsOf(view).map(c => c.split("|")[0])
    }

    function head(view, column) {
        tryVerify(() => findChild(view, "head." + column) !== null)

        return findChild(view, "head." + column)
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
        compare(head(view, 0).Accessible.name, "Nummer, " + de.t("report.sortUp"))

        mouseClick(head(view, 0))
        compare(firstColumn(view), ["100", "12A", "7", "2"])
        compare(head(view, 0).Accessible.name, "Nummer, " + de.t("report.sortDown"))

        mouseClick(head(view, 0))
        compare(firstColumn(view), ["12A", "2", "100", "7"])
        verify(!head(view, 0).sorted)

        // Another column starts again with up.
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
        verify(first.focusPolicy & Qt.TabFocus)
        compare(first.Accessible.role, Accessible.Button)
        compare(first.Accessible.name, "Nummer")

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
    // Each table of a report has its own order; a new report starts over.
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
        mouseClick(findChild(list.itemAtIndex(1).item, "head.0"))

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

    // A change while the module goes out of view does not make a report in the dark.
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
        // Sorted up by the keys: 80 (0920) before 79 (0921).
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
        // The head of the second table is line 4 (title, head, a row, title, head).
        tryVerify(() => list.itemAtIndex(4) !== null)
        mouseClick(findChild(list.itemAtIndex(4).item, "head.1"))
        mouseClick(findChild(list.itemAtIndex(4).item, "head.1"))
        compare(cellsOf(view), ["Kostüm|Mantel", "Requisit|Lampe", "Requisit|Brief"])

        fake.answers = ({ auszug: { tables: [table("0  INT. NEU", [["Requisit", "Seil"]]),
                                              table("1  INT. SAAL", [["Kostüm", "Mantel"]]), second] } })
        fake.switched()
        wait(view.pauseMs * 2)

        // The new first table and the old first one stay in order; the second stays turned.
        compare(cellsOf(view), ["Requisit|Seil", "Kostüm|Mantel", "Requisit|Lampe", "Requisit|Brief"])
    }

    // The same report as before: the table is not set again.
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

    // Two rows alike (a reply said twice in a scene) are two rows: one is chosen, the arrow goes on.
    function test_rows_alike_are_chosen_one_at_a_time() {
        const view = make()
        const rows = [["Ja."], ["Ja."], ["Nein."]]
        fake.answers = ({ szenen: { tables: [{ title: "Dialog", head: ["Text"], rows: rows,
                                               keys: rows.map(r => [r[0].toLowerCase()]), scenes: ["s1", "s1", "s1"] }] } })
        show(view, "szenen")
        mouseClick(lineOf(view, "Ja."))
        findChild(view, "reportLines").forceActiveFocus()

        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Down)

        const chosen = []
        const list = findChild(view, "reportLines")
        for (let i = 0; i < list.count; i++) {
            list.positionViewAtIndex(i, ListView.Beginning)
            tryVerify(() => list.itemAtIndex(i) !== null)
            const item = list.itemAtIndex(i).item
            if (item.objectName === "reportRow" && item.chosen) {
                chosen.push(item.children[0].children[0].text)
            }
        }
        compare(chosen, ["Nein."])
    }

    // Two tables of one title (two scenes of the same number and heading in the extract): the
    // sort is for the one that was clicked.
    function test_tables_of_one_title_are_sorted_each_for_itself() {
        const view = make()
        const table = rows => ({ title: "1  INT. SAAL", head: ["Kategorie", "Element"], rows: rows,
                                 keys: rows.map(r => r.map(c => c.toLowerCase())), scenes: rows.map(r => "") })
        fake.answers = ({ auszug: { tables: [table([["Requisit", "Lampe"], ["Requisit", "Brief"]]),
                                              table([["Requisit", "Seil"], ["Requisit", "Axt"]])] } })
        view.pick("auszug")
        waitForRendering(view)
        const list = findChild(view, "reportLines")
        tryVerify(() => list.itemAtIndex(5) !== null)
        mouseClick(findChild(list.itemAtIndex(5).item, "head.1"))

        compare(cellsOf(view), ["Requisit|Lampe", "Requisit|Brief", "Requisit|Axt", "Requisit|Seil"])
    }
}
