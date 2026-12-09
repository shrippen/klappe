import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The search limited to a kind of line (K-81) on a real session: the hits, an empty kind, and
// the hits saved as a CSV report with scene, page, kind and line. The words follow the language
// of the surface (CI runs in English), so the test reads them from the catalogue.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function read(url) {
        const request = new XMLHttpRequest()
        request.open("GET", url, false)
        request.send()
        return request.status === 200 ? request.responseText : null
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            const words = JSON.parse(ctl.texts)
            const t = key => words[key]
            if (!ctl.createProject(base + "/search-hits-test", "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }
            const text = "INT. SAAL - NACHT\n\nEs ist Nacht.\n"
            ctl.editScript(text)

            const kinds = JSON.parse(ctl.searchKindList())
            if (kinds.length < 2 || kinds[0].name !== "heading" || t(kinds[0].key) === undefined) {
                return root.fail("the kinds are not listed: " + JSON.stringify(kinds))
            }

            const find = kind => ctl.findInScript(text, "nacht", "ignore", "", kind)
            if (find("") !== "[[12,17],[26,31]]") {
                return root.fail("without a kind: " + find(""))
            }
            if (find("heading") !== "[[12,17]]") {
                return root.fail("in headings: " + find("heading"))
            }
            if (find("lyrics") !== "[]") {
                return root.fail("in a kind with nothing in it: " + find("lyrics"))
            }
            if (ctl.findInScript(text, "NACHT", "match", "", "action") !== "[]") {
                return root.fail("case did not count with a kind")
            }

            const file = base + "/Treffer Ärger.csv"
            // Nothing found writes the head only.
            if (!ctl.exportHits("nacht", "ignore", "", "lyrics", "csv", base + "/Leer.csv")) {
                return root.fail("a search without hits was not written: " + ctl.status)
            }
            if (read(base + "/Leer.csv").split(/\r?\n/).filter(l => l !== "").length !== 1) {
                return root.fail("a search without hits wrote rows")
            }
            if (!ctl.exportHits("nacht", "ignore", "", "heading", "csv", base + "/Treffer Ärger")) {
                return root.fail("the report was not written: " + ctl.status)
            }
            const csv = read(file)
            if (csv === null) {
                return root.fail("no file at " + file)
            }
            const lines = csv.split(/\r?\n/).filter(l => l !== "")
            const head = [t("report.scene"), t("report.page"), t("report.kind"), t("report.line")]
            if (lines[0] !== head.join(",")) {
                return root.fail("the head: " + lines[0])
            }
            const row = ["1", "1", t("search.kind.heading"), "INT. SAAL - NACHT"]
            if (lines.length !== 2 || lines[1] !== row.join(",")) {
                return root.fail("the rows: " + JSON.stringify(lines))
            }
            if (ctl.exportHits("nacht", "ignore", "", "heading", "png", base + "/Treffer.png")) {
                return root.fail("a format that is none was written")
            }
            Qt.exit(0)
        }
    }
}
