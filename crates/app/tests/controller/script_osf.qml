import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The screenplay as Open Screenplay (K-09): a project without screenplay writes nothing; a name
// typed without `.osf` gets it and never replaces a file; the status names the file and what
// the format has no place for. The project is the test's own.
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
            const dir = base + "/script-osf-test"
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (ctl.exportScriptFile("osf", base + "/Leer.osf") || size(base + "/Leer.osf") !== -1) {
                return root.fail("a project without screenplay wrote a Open Screenplay file")
            }

            // A section has no place in the file; the note goes along as a note.
            ctl.editScript("# Akt eins\n\nINT. SAAL - TAG\n\nAnna tritt ein. [[Licht prüfen]]\n")
            if (!ctl.exportScriptFile("osf", base + "/Buch Ärger")) {
                return root.fail("export failed: " + ctl.status)
            }
            if (size(base + "/Buch Ärger.osf") <= 0) {
                return root.fail("no file at " + base + "/Buch Ärger.osf")
            }
            if (ctl.status.indexOf("Buch Ärger.osf") < 0) {
                return root.fail("the status does not name the file: " + ctl.status)
            }
            // The words follow the language of the surface (CI runs in English).
            const lost = JSON.parse(ctl.texts)["script.osfLost"].replace("{list}", "")
            if (ctl.status.indexOf(lost) < 0) {
                return root.fail("the status does not say what is left out: " + ctl.status)
            }

            // Typing the name without the extension does not replace the file under it.
            if (ctl.exportScriptFile("osf", base + "/Buch Ärger")) {
                return root.fail("export over an existing file by typing its name reported success")
            }
            Qt.exit(0)
        }
    }
}
