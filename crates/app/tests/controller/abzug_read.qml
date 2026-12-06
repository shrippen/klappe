import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// D-70 A3 and F4: a card offload of this machine becomes a source of the material and is read
// in on a thread of the bridge. The run in the report is taken when the project opens; a second
// run, appended to the report while the project is open, is taken by a later look
// (`checkAbzug`, which a timer of the window calls every few seconds); a run is taken once. The
// report and the files are invented, the second run is appended by qml_tests.rs as soon as this
// scenario has exported a marker file.
Item {
    id: root

    property string base: StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
    property int phase: 0

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // Reports a failure and tells the caller to stop.
    function failed(text) {
        root.fail(text)
        return false
    }

    function material() { return JSON.parse(ctl.materialJson) }

    Connections {
        target: ctl
        function onMaterialBusyChanged() {
            if (root.phase > 0 && ctl.materialBusy === "") {
                root.next()
            }
        }
    }

    // The window's look, quicker: until the run that appears while the project is open is read.
    Timer {
        interval: 100
        repeat: true
        running: root.phase === 2
        onTriggered: {
            ctl.checkAbzug()
            if (ctl.materialBusy !== "") {
                running = false
            }
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            if (!ctl.openProject(root.base + "/abzug-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            // The opening took the run: its target is being read.
            if (ctl.materialBusy === "") {
                return root.fail("the offload was not read at the opening: " + ctl.status)
            }
            root.phase = 1
        }
    }

    function next() {
        if (root.phase === 1 && root.checkFirst()) {
            root.markOpen()
        } else if (root.phase === 2 && root.checkSecond()) {
            root.checkOnce()
        }
    }

    // The first run: a source named after its folder, with the recordings found.
    function checkFirst() {
        const view = material()
        if (view.sources.length !== 1 || view.sources[0].name !== "abzug-ziel") {
            return root.failed("the target is not the source: " + ctl.materialJson)
        }
        if (view.recordings.length !== 1) {
            return root.failed("the target was not read: " + ctl.materialJson)
        }
        if (!ctl.materialNotice.includes("A001") || !ctl.status.includes("A001")) {
            return root.failed("no word of the offload: " + ctl.materialNotice + " / " + ctl.status)
        }
        return true
    }

    // The project stays open and nothing is new: a look reads nothing. The marker tells the
    // test that a second run may appear in the report now; the timer above finds it.
    function markOpen() {
        ctl.checkAbzug()
        if (ctl.materialBusy !== "") {
            return root.fail("a look without news read a source")
        }
        if (!ctl.exportTo("svg", "cut", "a4", root.base + "/abzug-marke.svg")) {
            return root.fail("the marker was not written: " + ctl.status)
        }
        root.phase = 2
    }

    function checkSecond() {
        const names = material().sources.map(s => s.name).sort()
        if (names.length !== 2 || names[0] !== "abzug-ziel" || names[1] !== "abzug-ziel2") {
            return root.failed("the second target is no source: " + ctl.materialJson)
        }
        return true
    }

    // Both runs are taken: neither a look nor a new opening reads anything again.
    function checkOnce() {
        ctl.checkAbzug()
        if (ctl.materialBusy !== "") {
            return root.fail("a run was taken twice (look)")
        }
        root.phase = 0
        if (!ctl.closeProject() || !ctl.openProject(root.base + "/abzug-projekt")) {
            return root.fail("reopening failed: " + ctl.status)
        }
        ctl.materialShow("")
        if (ctl.materialBusy !== "" || material().sources.length !== 2) {
            return root.fail("a run was taken twice (opening): " + ctl.materialJson)
        }
        Qt.exit(0)
    }
}
