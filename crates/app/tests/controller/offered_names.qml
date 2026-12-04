import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The file name offered for an output follows one rule for every output: spaces, "/", "·" and
// "–" become "-" (the screenplay as PDF and as FDX, as for plans). The project is the test's own.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.createProject(base + "/offered-names-test", "Nacht·Wache – Akt 1/2")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (!ctl.scriptFile("pdf").endsWith("/Nacht-Wache---Akt-1-2.pdf")) {
                return root.fail("the PDF offered is " + ctl.scriptFile("pdf"))
            }
            if (!ctl.scriptFile("fdx").endsWith("/Nacht-Wache---Akt-1-2.fdx")) {
                return root.fail("the FDX offered is " + ctl.scriptFile("fdx"))
            }

            Qt.exit(0)
        }
    }
}
