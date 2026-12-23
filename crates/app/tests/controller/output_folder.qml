import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// Every output offers the folder of the last one, whatever dialog it came from; before the
// first output it is the one beside the project. The project is the test's own.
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
            const dir = base + "/output-folder-test"
            if (!ctl.createProject(dir, "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }
            if (!ctl.scriptFile("pdf").startsWith(base + "/")
                    || ctl.scriptFile("pdf").startsWith(dir + "/")) {
                return root.fail("before an output the folder is not beside the project: " + ctl.scriptFile("pdf"))
            }

            // The screenplay into the project's own folder: plans and reports offer that
            // folder now.
            ctl.editScript("INT. SAAL - TAG\n\nAnna tritt ein.\n")
            if (!ctl.exportScript(JSON.stringify({ paper: "a4", numbers: true, scope: "book" }), dir + "/Buch.pdf")) {
                return root.fail("screenplay export failed: " + ctl.status)
            }
            const offered = [["FDX", ctl.scriptFile("fdx")], ["plan", ctl.exportFile("pdf")], ["report", ctl.reportFile("figuren")]]
            for (const [what, url] of offered) {
                if (!url.startsWith(dir + "/")) {
                    return root.fail("the " + what + " is not offered in the folder of the screenplay: " + url)
                }
            }

            Qt.exit(0)
        }
    }
}
