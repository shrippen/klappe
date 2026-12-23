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

    // The request as the print dialog words it: scene numbers shown, no marks.
    function request(more) {
        return JSON.stringify(Object.assign({ paper: "letter", numbers: true, scope: "book" }, more))
    }

    function preview(more) {
        return JSON.parse(ctl.previewScript(request(more), -1))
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

            if (ctl.exportScript(request({}), base + "/Leer.pdf") || size(base + "/Leer.pdf") !== -1) {
                return root.fail("a project without screenplay wrote a PDF")
            }
            if (script().paper !== "a4") {
                return root.fail("a refused output changed the paper: " + ctl.projectJson)
            }

            ctl.editScript("INT. SAAL - TAG\n\nAnna tritt ein.\n")
            if (!ctl.exportScript(request({}), base + "/Buch Ärger")) {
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
            for (const good of [["scenes", "1"], ["pages", "1"]]) {
                const laid = preview({ scope: good[0], selection: good[1] })
                if (laid.error !== "" || laid.pages < 1) {
                    return root.fail("a list the book has was refused: " + JSON.stringify(laid))
                }
            }
            for (const bad of [["scenes", "7"], ["scenes", ""], ["pages", "x?"], ["sides", "Nobody"]]) {
                if (preview({ scope: bad[0], selection: bad[1] }).error === "") {
                    return root.fail("no message for " + bad)
                }
            }
            if (ctl.exportScript(request({ scope: "scenes", selection: "7" }), base + "/Szene7") || size(base + "/Szene7.pdf") !== -1) {
                return root.fail("an unknown scene wrote a PDF")
            }
            if (!ctl.exportScript(request({ scope: "scenes", selection: "1" }), base + "/Szene1") || size(base + "/Szene1.pdf") <= 0) {
                return root.fail("scene 1 was not written: " + ctl.status)
            }
            if (ctl.exportScript(request({ scope: "changed", revisions: true }), base + "/Geaendert") || size(base + "/Geaendert.pdf") !== -1) {
                return root.fail("changed pages without a locked version wrote a PDF")
            }
            // The dialog is told before a file is asked for.
            if (ctl.lockVersion("Drehfassung") !== "") {
                return root.fail("the version was not locked: " + ctl.status)
            }
            if (preview({ scope: "changed" }).error === "") {
                return root.fail("no message although no page changed")
            }

            // D-81: the preview hands out one page, with the first recipient across it, and
            // keeps neither paper nor head.
            const head = { top_left: "Entwurf", top_center: "", top_right: "", bottom_left: "",
                           bottom_center: "", bottom_right: "", first_page: true }
            if (preview({ paper: "a4", recipients: ["Dora"], lines: head }).error !== "") {
                return root.fail("the preview was refused")
            }
            const page = JSON.parse(ctl.previewPage(0))
            if (page.pages.length !== 1 || page.pages[0].watermark.text !== "Dora"
                    || !page.pages[0].texts.some(t => t.text === "Entwurf")) {
                return root.fail("unexpected preview page: " + JSON.stringify(page))
            }
            if (script().paper !== "letter" || JSON.parse(ctl.pageLinesJson()).top_left !== "") {
                return root.fail("a preview changed the project")
            }

            // K-16: one recipient is offered by name, several go into a folder, and files
            // there are named before they are overwritten.
            const two = request({ recipients: ["Dora", "Emil"] })
            const target = JSON.parse(ctl.printTarget(request({ recipients: ["Dora"] })))
            if (target.count !== 1 || !target.url.endsWith("/Nachtwache%20-%20Dora.pdf") && !target.url.endsWith("/Nachtwache - Dora.pdf")) {
                return root.fail("unexpected target: " + JSON.stringify(target))
            }
            let outcome = JSON.parse(ctl.exportScriptFolder(two, base, "keep"))
            if (!outcome.done || ctl.status.indexOf("2 PDF") < 0 || size(base + "/Nachtwache - Emil.pdf") <= 0) {
                return root.fail("two PDFs were not written: " + ctl.status)
            }
            outcome = JSON.parse(ctl.exportScriptFolder(two, base, "keep"))
            if (outcome.done || outcome.exist.length !== 2) {
                return root.fail("files there were not named: " + JSON.stringify(outcome))
            }
            if (!JSON.parse(ctl.exportScriptFolder(two, base, "overwrite")).done) {
                return root.fail("overwriting failed: " + ctl.status)
            }
            const jo = ctl.addPerson("Jo Berg", "costume")
            if (jo === "" || !JSON.parse(ctl.recipientList()).some(r => r.name === "Jo Berg")) {
                return root.fail("the team is not offered: " + ctl.recipientList())
            }
            if (JSON.parse(ctl.highlightColors()).length !== 4) {
                return root.fail("no highlight colours: " + ctl.highlightColors())
            }

            // Typing the name without the extension does not replace the file under it.
            if (ctl.exportScript(request({ paper: "a4" }), base + "/Buch Ärger")) {
                return root.fail("export over an existing file by typing its name reported success")
            }
            if (script().paper !== "letter") {
                return root.fail("a refused export changed the paper")
            }

            // K-38: head and foot in the window's words, kept in the project by the output.
            const lines = JSON.parse(ctl.pageLinesJson())
            if (lines.top_right.indexOf("{") !== 0 || lines.first_page || lines.placeholders.length !== 6) {
                return root.fail("unexpected default lines: " + JSON.stringify(lines))
            }
            lines.bottom_left = lines.placeholders[0].token + " {x}"
            lines.first_page = true
            delete lines.placeholders
            if (!ctl.exportScript(request({ lines: lines }), base + "/Fuss")) {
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
