import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// A rename that moves the folder and then cannot save the title (the folders of
// qml_tests.rs `write_locked_projects` cannot be written): the error is told, and the list of
// recent projects and the open project follow the folder all the same.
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
            const plain = (base + "/gesperrt").replace("file://", "")

            // A recent project that is not open.
            if (!ctl.openProject(plain + "/liste.klappe") || !ctl.closeProject()) {
                return root.fail("setup failed: " + ctl.status)
            }
            if (ctl.renameRecent(plain + "/liste.klappe", "Umbenannt") || ctl.status === "") {
                return root.fail("a title that cannot be saved must be told")
            }
            if (!paths().includes(plain + "/Umbenannt.klappe") || paths().includes(plain + "/liste.klappe")) {
                return root.fail("the list does not follow the folder: " + ctl.recentJson)
            }

            // The open project.
            if (!ctl.openProject(plain + "/offen.klappe")) {
                return root.fail("open failed: " + ctl.status)
            }
            if (ctl.renameFolder("Offen") || ctl.status === "") {
                return root.fail("a title that cannot be saved must be told")
            }
            const folder = JSON.parse(ctl.projectJson).folder.path
            if (folder !== plain + "/Offen.klappe" || paths()[0] !== folder) {
                return root.fail("window and list do not follow the folder: " + folder + " " + ctl.recentJson)
            }
            Qt.exit(0)
        }
    }
}
