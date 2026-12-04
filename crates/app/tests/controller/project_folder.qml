import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// The project's folder follows its title and can move (D-67), for the open project and for a
// recent one on the start page: the list of recent projects holds the new path in the old one's
// place, the project goes on in the new folder, a taken name gets "(2)", a blank title is refused.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function paths() {
        return JSON.parse(ctl.recentJson).map(r => r.path)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            const folder = base + "/folder-test"
            const plain = folder.replace("file://", "")
            // `ziel` and a project in it, which makes the folder.
            if (!ctl.createProject(folder + "/ziel/belegt", "Belegt") || !ctl.closeProject()) {
                return root.fail("setup failed: " + ctl.status)
            }
            if (!ctl.createProject(folder + "/alt", "Alt")) {
                return root.fail("setup failed: " + ctl.status)
            }

            // The open project: title and folder together.
            if (ctl.renameFolder("  ") || ctl.status === "") {
                return root.fail("a blank title must be refused with a message")
            }
            if (!ctl.renameFolder("Mein Film")) {
                return root.fail("rename failed: " + ctl.status)
            }
            const renamed = plain + "/Mein-Film.klappe"
            if (ctl.title !== "Mein Film" || ctl.status !== "") {
                return root.fail("the header did not follow: " + ctl.title + " / " + ctl.status)
            }
            if (JSON.parse(ctl.projectJson).folder.path !== renamed) {
                return root.fail("the session is not in the new folder: " + ctl.projectJson)
            }
            if (JSON.parse(ctl.projectJson).folder.draft) {
                return root.fail("a folder outside the drafts is no draft")
            }
            if (paths()[0] !== renamed || paths().some(p => p.endsWith("/alt"))) {
                return root.fail("the recent list still holds the old folder: " + ctl.recentJson)
            }

            // The session writes into the new folder.
            if (!ctl.addLocation("Halle", "indoor", "8", "6", "3", "[\"\",\"\",\"\"]") || !ctl.save()) {
                return root.fail("saving in the new folder failed: " + ctl.status)
            }

            // A move keeps the name, a taken name gets a number.
            if (!ctl.moveFolder(folder + "/ziel")) {
                return root.fail("move failed: " + ctl.status)
            }
            const moved = plain + "/ziel/Mein-Film.klappe"
            if (JSON.parse(ctl.projectJson).folder.path !== moved || paths()[0] !== moved) {
                return root.fail("the move did not reach the session or the list: " + ctl.recentJson)
            }
            if (!ctl.closeProject()) {
                return root.fail("close failed: " + ctl.status)
            }

            // A recent project that is not open: the same, through the start page.
            if (!ctl.renameRecent(moved, "Zweiter")) {
                return root.fail("rename of a recent project failed: " + ctl.status)
            }
            if (paths()[0] !== plain + "/ziel/Zweiter.klappe") {
                return root.fail("the list did not follow the rename: " + ctl.recentJson)
            }
            if (!ctl.renameRecent(plain + "/ziel/belegt", "Zweiter")) {
                return root.fail("rename to a taken name failed: " + ctl.status)
            }
            if (!paths().includes(plain + "/ziel/Zweiter (2).klappe")) {
                return root.fail("a taken name must get a number: " + ctl.recentJson)
            }
            Qt.exit(0)
        }
    }
}
