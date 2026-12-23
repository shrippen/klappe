import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The screenplay as a Word file (K-13): a project without screenplay writes nothing; a name
// typed without `.docx` gets it and never replaces a file; the status names the file. The
// project is the test's own.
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
            const dir = base + "/script-word-test"
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (ctl.exportScriptWord("shown", "left", base + "/Leer.docx") || size(base + "/Leer.docx") !== -1) {
                return root.fail("a project without screenplay wrote a Word file")
            }

            ctl.editScript("INT. SAAL - TAG\n\nAnna tritt ein. [[Licht prüfen]]\n")
            if (!ctl.exportScriptWord("shown", "comments", base + "/Wort Ärger")) {
                return root.fail("export failed: " + ctl.status)
            }
            if (size(base + "/Wort Ärger.docx") <= 0) {
                return root.fail("no file at " + base + "/Wort Ärger.docx")
            }
            if (ctl.status.indexOf("Wort Ärger.docx") < 0) {
                return root.fail("the status does not name the file: " + ctl.status)
            }

            // Typing the name without the extension does not replace the file under it.
            if (ctl.exportScriptWord("shown", "left", base + "/Wort Ärger")) {
                return root.fail("export over an existing file by typing its name reported success")
            }
            Qt.exit(0)
        }
    }
}
