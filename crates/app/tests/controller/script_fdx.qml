import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The screenplay as Final Draft (DB-72): a project without screenplay writes nothing; a name
// typed without `.fdx` gets it and never replaces a file; the status names the file and what
// FDX has no place for. The project is the test's own.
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
            const dir = base + "/script-fdx-test"
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (ctl.exportScriptFile("fdx", base + "/Leer.fdx") || size(base + "/Leer.fdx") !== -1) {
                return root.fail("a project without screenplay wrote an FDX file")
            }

            ctl.editScript("INT. SAAL - TAG\n\nAnna tritt ein. [[Licht prüfen]]\n")
            if (!ctl.exportScriptFile("fdx", base + "/Buch Ärger")) {
                return root.fail("export failed: " + ctl.status)
            }
            if (size(base + "/Buch Ärger.fdx") <= 0) {
                return root.fail("no file at " + base + "/Buch Ärger.fdx")
            }
            if (ctl.status.indexOf("Buch Ärger.fdx") < 0) {
                return root.fail("the status does not name the file: " + ctl.status)
            }
            // The words follow the language of the surface (CI runs in English).
            const lost = JSON.parse(ctl.texts)["script.fdxLost"].replace("{list}", "")
            if (ctl.status.indexOf(lost) < 0) {
                return root.fail("the status does not say what is left out: " + ctl.status)
            }

            // Typing the name without the extension does not replace the file under it.
            if (ctl.exportScriptFile("fdx", base + "/Buch Ärger")) {
                return root.fail("export over an existing file by typing its name reported success")
            }
            Qt.exit(0)
        }
    }
}
