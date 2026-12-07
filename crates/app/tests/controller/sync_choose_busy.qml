import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// Choosing the server folder (D-73) counts as busy until it is done: the window greys out
// "Abmelden" and "Jetzt abgleichen" meanwhile; then the state before comes back, and the run
// begins from there. The account's server answers nobody.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    /// Every state the sync showed after the choice, in order.
    property var seen: []

    Connections {
        target: ctl
        function onSyncStateChanged() {
            root.seen.push(ctl.syncState)
        }
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // Ends the test once the choice is over.
    Timer {
        id: over
        interval: 50
        repeat: true
        onTriggered: {
            if (ctl.syncState === "busy") {
                return
            }
            // `busy` from the choice, back to `""`, then the run that follows.
            if (root.seen[0] !== "") {
                return root.fail("the state before did not come back: " + JSON.stringify(root.seen))
            }
            Qt.exit(0)
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/abgleich-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }

            if (ctl.syncAccount === "") {
                return root.fail("the project has no account: " + ctl.status)
            }

            ctl.syncChoose("Filme")
            if (ctl.syncState !== "busy") {
                return root.fail("choosing a folder is not busy: '" + ctl.syncState + "'")
            }
            root.seen = []
            over.start()
        }
    }
}
