import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The screenplay as PDF (DB-70) and its setup (DN-05, DB-31, DB-33): a project without
// screenplay writes nothing; the paper chosen for the output stays in the project; a name typed
// without `.pdf` gets it and never replaces a file; the project form's setup is kept whole, the
// words are German ones only. The project is the test's own.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function size(url) {
        const request = new XMLHttpRequest()
        request.open("GET", url, false)
        request.send()
        return request.status === 200 ? request.responseText.length : -1
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            const dir = base + "/script-pdf-test"
            const script = () => JSON.parse(ctl.projectJson).script
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }

            // The file offered is named by the title, next to the project folder.
            if (!ctl.scriptFile("pdf").endsWith("/Nachtwache.pdf")) {
                return root.fail("the file offered is " + ctl.scriptFile("pdf"))
            }

            if (ctl.exportScript("letter", "shown", "off", "book", "", base + "/Leer.pdf") || size(base + "/Leer.pdf") !== -1) {
                return root.fail("a project without screenplay wrote a PDF")
            }
            if (script().paper !== "a4") {
                return root.fail("a refused output changed the paper: " + ctl.projectJson)
            }

            ctl.editScript("INT. SAAL - TAG\n\nAnna tritt ein.\n")
            if (!ctl.exportScript("letter", "shown", "off", "book", "", base + "/Buch Ärger")) {
                return root.fail("export failed: " + ctl.status)
            }
            if (size(base + "/Buch Ärger.pdf") <= 0) {
                return root.fail("no file at " + base + "/Buch Ärger.pdf")
            }
            if (script().paper !== "letter") {
                return root.fail("the project did not keep the paper: " + ctl.projectJson)
            }
            if (ctl.status.indexOf("Buch Ärger.pdf") < 0) {
                return root.fail("the status does not name the file: " + ctl.status)
            }

            // K-12: the scope of the output. A list the book lacks is told in words and writes
            // nothing; a scene the book has is written; changed pages need a locked version.
            if (ctl.printPartError("scenes", "1", "a4") !== "" || ctl.printPartError("pages", "1", "a4") !== "") {
                return root.fail("a list the book has was refused: " + ctl.printPartError("scenes", "1", "a4"))
            }
            for (const bad of [["scenes", "7"], ["scenes", ""], ["pages", "x?"], ["sides", "Nobody"]]) {
                if (ctl.printPartError(bad[0], bad[1], "a4") === "") {
                    return root.fail("no message for " + bad)
                }
            }
            if (ctl.exportScript("letter", "shown", "off", "scenes", "7", base + "/Szene7") || size(base + "/Szene7.pdf") !== -1) {
                return root.fail("an unknown scene wrote a PDF")
            }
            if (!ctl.exportScript("letter", "shown", "off", "scenes", "1", base + "/Szene1") || size(base + "/Szene1.pdf") <= 0) {
                return root.fail("scene 1 was not written: " + ctl.status)
            }
            if (ctl.exportScript("letter", "shown", "on", "changed", "", base + "/Geaendert") || size(base + "/Geaendert.pdf") !== -1) {
                return root.fail("changed pages without a locked version wrote a PDF")
            }
            // The dialog is told before a file is asked for.
            if (ctl.lockVersion("Drehfassung") !== "") {
                return root.fail("the version was not locked: " + ctl.status)
            }
            if (ctl.printPartError("changed", "", "letter") === "") {
                return root.fail("no message although no page changed")
            }

            // Typing the name without the extension does not replace the file under it.
            if (ctl.exportScript("a4", "shown", "off", "book", "", base + "/Buch Ärger")) {
                return root.fail("export over an existing file by typing its name reported success")
            }
            if (script().paper !== "letter") {
                return root.fail("a refused export changed the paper")
            }

            // K-38: head and foot in the window's words, kept in the project.
            const lines = JSON.parse(ctl.pageLinesJson())
            if (lines.top_right.indexOf("{") !== 0 || lines.first_page || lines.placeholders.length !== 6) {
                return root.fail("unexpected default lines: " + JSON.stringify(lines))
            }
            lines.bottom_left = lines.placeholders[0].token + " {x}"
            lines.first_page = true
            if (!ctl.setPageLines(JSON.stringify(lines))) {
                return root.fail("the lines were refused: " + ctl.status)
            }
            const again = JSON.parse(ctl.pageLinesJson())
            if (again.bottom_left !== lines.bottom_left || !again.first_page) {
                return root.fail("the lines are not kept: " + JSON.stringify(again))
            }
            // The print view is laid out anew when the project's view changes.
            const kept_lines = JSON.parse(ctl.projectJson).page_lines
            if (!kept_lines || kept_lines.bottom_left !== lines.bottom_left) {
                return root.fail("the project view lacks the lines: " + JSON.stringify(kept_lines))
            }
            if (ctl.scriptPrintJson().indexOf("Nachtwache {x}") < 0) {
                return root.fail("the print view lacks the foot")
            }

            // The form: the setup is kept whole, English words are never international.
            if (!ctl.setScriptSetup("de", "international", "a4", "on", "on", "automatic", 5, "off")) {
                return root.fail("the setup was refused: " + ctl.status)
            }
            let kept = script()
            if (kept.words !== "international" || kept.paper !== "a4" || !kept.contd_after_action || kept.line_slack !== "on"
                    || kept.scene_numbering !== "automatic" || kept.first_scene !== 5 || kept.scene_continued !== "off"
                    || !kept.locked_pages) {
                return root.fail("the setup is not kept: " + JSON.stringify(kept))
            }
            if (!ctl.setScriptSetup("en", "international", "a4", "on", "off", "automatic", 5, "off")) {
                return root.fail("the english setup was refused: " + ctl.status)
            }
            if (script().words !== "local" || script().language !== "en") {
                return root.fail("English words stayed international: " + JSON.stringify(script()))
            }

            Qt.exit(0)
        }
    }
}
