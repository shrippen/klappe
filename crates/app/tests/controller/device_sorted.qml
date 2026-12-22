import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// Sorting material needs the device id as well: an unusable one (qml_tests.rs) is told in
// `deviceNotice`, beside the status line's "2 files sorted".
Item {
    id: root

    property string source: ""
    property bool sorting: false

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Connections {
        target: ctl
        function onMaterialBusyChanged() {
            if (ctl.materialBusy !== "") {
                return
            }
            // The status line comes right after.
            Qt.callLater(root.sorting ? root.check : root.sort)
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/geraet-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            root.source = ctl.materialAdd(base + "/geraet-karte")
            if (root.source === "") {
                return root.fail("the source was not added: " + ctl.status)
            }
        }
    }

    function sort() {
        const folders = "Neu/{datei}"
        const preview = JSON.parse(ctl.materialSortPreview(root.source, folders, false))
        root.sorting = true
        if (!ctl.materialSort(root.source, folders, false, preview.plan)) {
            root.fail("sorting did not start: " + ctl.status)
        }
    }

    function check() {
        if (ctl.deviceNotice.indexOf("geraet.unbrauchbar") < 0) {
            return root.fail("the new device id was not told: " + ctl.status)
        }
        if (ctl.status === "" || ctl.status.indexOf("geraet.unbrauchbar") >= 0) {
            return root.fail("the sorting was not told: " + ctl.status)
        }

        Qt.exit(0)
    }
}
