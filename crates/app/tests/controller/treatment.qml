import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The treatment as PDF (K-18): the file is named by the typed name, the status says which
// scenes were left out for want of a synopsis, the project keeps its paper; a book without
// synopsis or without scene writes nothing. The project is the test's own.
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
            const dir = base + "/treatment-test"
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (ctl.exportTreatment("letter", base + "/Treatment ohne Szene") || size(base + "/Treatment ohne Szene.pdf") !== -1) {
                return root.fail("a project without scene wrote a treatment")
            }

            ctl.editScript("INT. SAAL - TAG #1#\n\nAnna tritt ein.\n")
            if (ctl.exportTreatment("letter", base + "/Treatment leer") || size(base + "/Treatment leer.pdf") !== -1) {
                return root.fail("a book without synopsis wrote a treatment")
            }

            ctl.editScript("# AKT\n\nINT. SAAL - TAG #1#\n\n= Anna kommt an.\n\nINT. HOF - TAG #2#\n\nEin Hund.\n\n"
                           + "INT. KELLER - TAG #3#\n\nStille.\n")
            if (!ctl.exportTreatment("letter", base + "/Treatment Ärger")) {
                return root.fail("export failed: " + ctl.status)
            }
            if (size(base + "/Treatment Ärger.pdf") <= 0) {
                return root.fail("no file at " + base + "/Treatment Ärger.pdf")
            }
            // The names of the scenes left out, in either language.
            if (ctl.status.indexOf("Treatment Ärger.pdf") < 0 || ctl.status.indexOf("2 ") < 0
                    || ctl.status.indexOf("(2, 3)") < 0) {
                return root.fail("the status does not name the file and the scenes left out: " + ctl.status)
            }
            if (JSON.parse(ctl.projectJson).script.paper !== "a4") {
                return root.fail("the treatment changed the project's paper: " + ctl.projectJson)
            }

            // A typed name does not replace a file.
            if (ctl.exportTreatment("a4", base + "/Treatment Ärger")) {
                return root.fail("export over an existing file reported success")
            }

            Qt.exit(0)
        }
    }
}
