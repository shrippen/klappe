import QtQuick
import io.github.shrippen.klappe
import "lib"

// D-71: the controller says every time a shot is picked (list, timeline, script chip), also for
// the shot that is selected already, so the shot panel can show its fields again.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    property var picked: []

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Connections {
        target: ctl
        function onShotPicked(id) {
            root.picked.push(id)
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            if (!ctl.openProject(Qt.resolvedUrl("../../../../testdata/beispiel.klappe"))) {
                return root.fail("project did not open")
            }
            const first = JSON.parse(ctl.shotsJson)[0].id

            ctl.selectShot(first)
            ctl.selectShot(first)
            if (root.picked.length !== 2 || root.picked[1] !== first) {
                return root.fail("selectShot twice: " + JSON.stringify(root.picked))
            }

            if (!ctl.showLink("shot", first, 0) || root.picked.length !== 3) {
                return root.fail("a chip's link: " + JSON.stringify(root.picked))
            }

            ctl.selectShot("no-such-shot")
            if (root.picked.length !== 3) {
                return root.fail("an unknown shot says nothing: " + JSON.stringify(root.picked))
            }
            Qt.exit(0)
        }
    }
}
