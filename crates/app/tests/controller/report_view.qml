import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The reports module (D-78) with the real controller and session: the view of the example's
// scene report holds the scenes of the project in the file's columns, the statistics are
// several tables, the dialogue is of the chosen character, and a book without scenes is an
// empty surface with the session's words. A row names its scene and sorts by the session's
// keys; a change of the book makes the visible view show the new row, once, after a pause, with
// sort and filter kept. Compared with the catalogue (`texts.t`), not with German: CI runs
// English.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }
    ReportsView {
        id: view
        width: 1200
        height: 800
        texts: texts
        controller: ctl
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // Counts how often the view takes new tables.
    property int taken: 0
    Connections {
        target: view
        function onShownChanged() {
            root.taken++
        }
    }

    function same(actual, expected) {
        return JSON.stringify(actual) === JSON.stringify(expected)
    }

    function named(item, name) {
        if (item.objectName === name) {
            return item
        }
        for (const child of item.children) {
            const found = named(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            // A copy of the example: the book is changed below.
            if (!ctl.openProject(base + "/berichte-projekt")) {
                return fail("project did not open")
            }
            view.visible = true

            // The list is the controller's, every report once; the revisions wait for a version, those by day for a schedule.
            if (view.reports.length !== 15 || view.ready.includes("revisionen") || !view.ready.includes("szenen")) {
                return fail("the list: " + JSON.stringify(view.reports) + " ready " + JSON.stringify(view.ready))
            }

            view.pick("szenen")
            const scenes = JSON.parse(ctl.projectJson).scenes.filter(s => s.inBook)
            const table = view.tables[0]
            if (view.error !== "" || view.tables.length !== 1 || table.title !== texts.t("report.szenen")) {
                return fail("scene report: " + JSON.stringify(view.shown))
            }
            if (!same(table.head.slice(0, 4), [texts.t("field.number"), texts.t("report.heading"),
                                               texts.t("report.synopsis"), texts.t("report.length")])) {
                return fail("head: " + JSON.stringify(table.head))
            }
            if (table.rows.length === 0 || table.rows.length !== scenes.length) {
                return fail("rows: " + table.rows.length + " of " + scenes.length + " scenes")
            }
            for (let i = 0; i < scenes.length; i++) {
                if (table.rows[i][0] !== scenes[i].number || !table.rows[i][1].includes(scenes[i].heading.trim().split(" ")[0])) {
                    return fail("row " + i + ": " + JSON.stringify(table.rows[i]) + " for " + scenes[i].heading)
                }
            }
            if (named(view, "reportEmpty").visible || !named(view, "reportTables").visible) {
                return fail("a scene report must show its table")
            }

            // A row names its scene and holds a sort key for each cell: the numbers sort by value.
            if (!same(table.scenes, scenes.map(s => s.id)) || table.keys.length !== table.rows.length) {
                return fail("scenes of the rows: " + JSON.stringify(table.scenes) + " keys " + JSON.stringify(table.keys))
            }
            const tableView = named(view, "reportTables")
            tableView.cycleSort(table.title + "\u001f1", 0)
            const sorted = tableView.lines.filter(l => l.kind === "row").map(l => l.cells[0])
            const byValue = table.rows.map((r, i) => ({ n: r[0], key: table.keys[i][0] })).sort((a, b) => a.key < b.key ? -1 : (a.key > b.key ? 1 : 0)).map(r => r.n)
            if (!same(sorted, byValue)) {
                return fail("sorted by number: " + JSON.stringify(sorted) + " not " + JSON.stringify(byValue))
            }
            if (named(view, "reportFilter").placeholderText !== texts.t("report.viewFilter")) {
                return fail("the filter has no text")
            }

            // The book changes while the view is in view: the new synopsis shows after a pause,
            // in one new calculation, and the sort stays.
            root.taken = 0
            ctl.editScript(root.withSynopsis(ctl.scriptText, "Im Test geändert"))
            if (root.taken !== 0) {
                return fail("made at once, not after a pause")
            }
            live.start()
        }
    }

    // `text` with a synopsis under its first scene heading.
    function withSynopsis(text, synopsis) {
        const first = text.search(/^(INT|EXT)[^\n]*$/m)
        const end = text.indexOf("\n", first)

        return text.slice(0, end) + "\n\n= " + synopsis + text.slice(end)
    }

    Timer {
        id: live
        interval: view.pauseMs * 3
        onTriggered: {
            const now = view.tables[0].rows
            if (root.taken !== 1) {
                return fail("made " + root.taken + " times for one change")
            }
            if (!now.some(r => r[2].includes("Im Test geändert"))) {
                return fail("the new synopsis is not in the view: " + JSON.stringify(now))
            }
            // The head still says it is sorted up by the first column.
            const head = named(view, "reportTables").lines.find(l => l.kind === "head")
            if (!head || head.sorted !== 0 || head.descending) {
                return fail("the sort is gone: " + JSON.stringify(head))
            }

            // Out of view: nothing is made; back in view: once.
            view.visible = false
            root.taken = 0
            ctl.editScript(root.withSynopsis(ctl.scriptText, "Noch einmal geändert"))
            idle.start()
        }
    }

    Timer {
        id: idle
        interval: view.pauseMs * 3
        onTriggered: {
            if (root.taken !== 0) {
                return fail("made while out of view")
            }
            view.visible = true
            if (root.taken !== 1 || !view.tables[0].rows.some(r => r[2].includes("Noch einmal geändert"))) {
                return fail("not made once when shown: " + root.taken)
            }
            finish()
        }
    }

    // The statistics: several tables, each with its title.
    function checkStatistics() {
        view.pick("statistik")
        if (view.tables.length < 2 || view.tables.some(t => t.title === "" || t.head.length === 0)) {
            return fail("statistics: " + JSON.stringify(view.shown))
        }
        return true
    }

    // The dialogue: the controller's characters, the table is the chosen one's.
    function checkDialogue() {
        const figures = JSON.parse(ctl.dialogueFigures())
        if (figures.length === 0) {
            return fail("the example has no replies")
        }
        view.report = "dialog"
        view.figure = figures[0].id
        view.refresh()
        if (view.error !== "" || view.tables.length !== 1 || view.tables[0].rows.length === 0) {
            return fail("dialogue: " + JSON.stringify(view.shown))
        }
        // Its rows name the scene a reply is in.
        if (view.tables[0].scenes.some(id => id === "")) {
            return fail("a reply without a scene: " + JSON.stringify(view.tables[0].scenes))
        }
        return true
    }

    // Another project from an open one (`loaded` stays true): nothing of the old table is left,
    // and nothing is picked again here. A book without a scene: the session's words.
    function checkOtherProject() {
        const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test/report-view"
        if (!ctl.createProject(base, "Leer")) {
            return fail("new project: " + ctl.status)
        }
        if (view.report !== "" || view.tables.length !== 0 || named(view, "reportTables").visible
                || !named(view, "reportEmpty").visible) {
            return fail("the table of the old project stays: " + view.report + " " + JSON.stringify(view.shown))
        }

        view.pick("szenen")
        if (view.error !== texts.t("error.noBookScenes") || !named(view, "reportEmpty").visible
                || named(view, "reportTables").visible) {
            return fail("empty book: " + JSON.stringify(view.shown))
        }
        return true
    }

    // The figures over the running time (K-76) come drawn, in the order asked for.
    function checkCourse() {
        view.pick("verlauf")
        const course = view.shown.course
        if (view.error !== "" || !course || course.rows.length === 0 || course.scenes.length === 0
                || !named(view, "figureCourse").visible) {
            return fail("figures over time: " + JSON.stringify(view.shown))
        }
        view.order = "szenen"
        view.refresh()
        const counts = view.shown.course.rows.map(r => r.marks.length)
        if (!same(counts, counts.slice().sort((a, b) => b - a))) {
            return fail("not by scene count: " + JSON.stringify(counts))
        }
        return true
    }

    function finish() {
        if (checkStatistics() && checkDialogue() && checkCourse() && checkOtherProject()) {
            Qt.exit(0)
        }
    }
}
