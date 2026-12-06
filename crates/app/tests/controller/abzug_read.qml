import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// D-70 A3 and F4: a card offload of this machine becomes a source of the material and is read
// in on a thread of the bridge. The run in the report is taken when the project opens; a second
// run, appended to the report while the project is open, is taken by a later look
// (`checkAbzug`, which a timer of the window calls every few seconds); a third run whose target
// is a drive that is out is taken when the drive is plugged in; a fourth run whose drive never
// comes back is shown as waiting and can be given up; a run is read in once. The report
// and the files are invented; qml_tests.rs appends the runs and makes the third folder as soon
// as this scenario has exported a marker file for each step.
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

    function names() { return material().sources.map(s => s.name).sort() }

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
        id: look
        interval: 100
        repeat: true
        onTriggered: {
            ctl.checkAbzug()
            if (root.phase === 4 && ctl.offloadWaiting === "") {
                stop()
                root.mark("abzug-marke4.svg", 5)
            } else if (root.phase === 5 && ctl.offloadWaiting.includes("abzug-ziel4")) {
                stop()
                if (root.giveUp()) {
                    root.checkOnce()
                }
            } else if (root.phase < 4 && ctl.materialBusy !== "") {
                stop()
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
            root.mark("abzug-marke.svg", 2)
        } else if (root.phase === 2 && root.checkSecond()) {
            root.mark("abzug-marke2.svg", 3)
        } else if (root.phase === 3 && root.checkThird()) {
            root.mark("abzug-marke3.svg", 4)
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

    // The project stays open. The marker tells the test what to play next; the look finds it.
    // Before the first step nothing is new: a look reads nothing.
    function mark(name, phase) {
        if (phase === 2) {
            ctl.checkAbzug()
            if (ctl.materialBusy !== "") {
                return root.fail("a look without news read a source")
            }
        }
        if (!ctl.exportTo("svg", "cut", "a4", root.base + "/" + name)) {
            return root.fail("the marker was not written: " + ctl.status)
        }
        root.phase = phase
        look.start()
    }

    // The second run is read; the third waits for its drive and makes no source.
    function checkSecond() {
        const names = root.names()
        if (names.length !== 2 || names[0] !== "abzug-ziel" || names[1] !== "abzug-ziel2") {
            return root.failed("the second target is no source: " + ctl.materialJson)
        }
        return true
    }

    // The drive is plugged in while the project is open: the third run is read.
    function checkThird() {
        const names = root.names()
        if (names.length !== 3 || names[2] !== "abzug-ziel3") {
            return root.failed("the drive's run was not read: " + ctl.materialJson)
        }
        return true
    }

    // The fourth run waits and is named; giving up ends it.
    function giveUp() {
        const waiting = ctl.offloadWaiting
        if (!waiting.includes("A001") || !waiting.includes("abzug-ziel4") || waiting.includes("abzug-ziel3")) {
            return root.failed("the waiting run is not named: " + waiting)
        }
        ctl.offloadGiveUp()
        if (ctl.offloadWaiting !== "") {
            return root.failed("giving up left the waiting: " + ctl.offloadWaiting)
        }
        return true
    }

    // All runs are read in: neither a look nor a new opening reads anything again.
    function checkOnce() {
        ctl.checkAbzug()
        if (ctl.materialBusy !== "") {
            return root.fail("a run was read twice (look)")
        }
        root.phase = 0
        if (!ctl.closeProject() || !ctl.openProject(root.base + "/abzug-projekt")) {
            return root.fail("reopening failed: " + ctl.status)
        }
        ctl.materialShow("")
        if (ctl.materialBusy !== "" || material().sources.length !== 3 || ctl.offloadWaiting !== "") {
            return root.fail("a run was read twice (opening): " + ctl.materialJson)
        }
        Qt.exit(0)
    }
}
