import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The reports module (D-78) with the real controller and session: the view of the example's
// scene report holds the scenes of the project in the file's columns, the statistics are
// several tables, the dialogue is of the chosen character, and a book without scenes is an
// empty surface with the session's words. Compared with the catalogue (`texts.t`), not with
// German: CI runs English.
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
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test/report-view"
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return fail("project did not open")
            }
            view.visible = true

            // The list is the controller's, every report once; only the revisions wait for a version.
            if (view.reports.length !== 10 || view.ready.includes("revisionen") || !view.ready.includes("szenen")) {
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

            // The statistics: several tables, each with its title.
            view.pick("statistik")
            if (view.tables.length < 2 || view.tables.some(t => t.title === "" || t.head.length === 0)) {
                return fail("statistics: " + JSON.stringify(view.shown))
            }

            // The dialogue: the controller's characters, the table is the chosen one's.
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

            // Another project from an open one (`loaded` stays true): nothing of the old
            // table is left, and nothing is picked again here.
            if (!ctl.createProject(base, "Leer")) {
                return fail("new project: " + ctl.status)
            }
            if (view.report !== "" || view.tables.length !== 0 || named(view, "reportTables").visible
                    || !named(view, "reportEmpty").visible) {
                return fail("the table of the old project stays: " + view.report + " " + JSON.stringify(view.shown))
            }

            // A book without a scene: the session's words on the empty surface.
            view.pick("szenen")
            if (view.error !== texts.t("error.noBookScenes") || !named(view, "reportEmpty").visible
                    || named(view, "reportTables").visible) {
                return fail("empty book: " + JSON.stringify(view.shown))
            }
            Qt.exit(0)
        }
    }
}
