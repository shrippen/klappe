import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// K-24: the project's own words through the controller. A word is one undo step, a refusal has
// the service's text; an own prefix makes a line a heading (suggestions and kinds), an own time
// of day is offered after the dash. The folder is a copy of the example (made by qml_tests.rs).
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    property bool reading: false

    // The window quits once the source is read.
    Connections {
        target: ctl
        function onMaterialBusyChanged() {
            if (root.reading && ctl.materialBusy === "") {
                Qt.exit(0)
            }
        }
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function words() { return JSON.parse(ctl.projectJson).words }
    function suggested(line) {
        const found = ctl.scriptSuggest("x\n\n" + line, 2, "a", "")
        return found === "" ? [] : JSON.parse(found).options
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/woerter-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }

            const kind = () => ctl.scriptKinds("\nTRAUM HOF - VORABEND\n\n")[1]
            const before = kind()
            if (!ctl.addWord("prefixes", "traum.", "") || words().prefixes.join() !== "TRAUM" || ctl.undoStep !== "AddWord") {
                return root.fail("the prefix was not added: " + ctl.status + " " + ctl.undoStep)
            }
            if (kind() === before) {
                return root.fail("the own prefix must make a heading")
            }
            if (ctl.addWord("prefixes", "Traum", "") || ctl.status === "") {
                return root.fail("a double word must be refused with a text")
            }
            ctl.clearStatus()
            if (ctl.addWord("times", "  ", "day")) {
                return root.fail("an empty word must be refused")
            }
            ctl.clearStatus()

            if (!ctl.addWord("times", "Vorabend", "night") || words().times[0].light !== "night") {
                return root.fail("the time was not added: " + ctl.status)
            }
            if (suggested("INT. HOF - VORA").join() !== "VORABEND") {
                return root.fail("the own time is not offered: " + suggested("INT. HOF - VORA"))
            }
            if (suggested(">ABBL").join() !== ">ABBLENDE.") {
                return root.fail("the transition is not offered: " + suggested(">ABBL"))
            }
            const marked = line => JSON.parse(ctl.scriptSuggest("x\n\n" + line, 2, "a", "")).sel
            if (marked(">ABBL") !== 0 || marked("ABBL") !== -1) {
                return root.fail("only a line with > marks a transition")
            }

            ctl.undo()
            ctl.undo()
            if (kind() !== before) {
                return root.fail("undo must take the prefix back: " + JSON.stringify(words()))
            }
            ctl.redo()
            if (!ctl.removeWord("prefixes", "TRAUM") || words().prefixes !== undefined || ctl.undoStep !== "RemoveWord") {
                return root.fail("the prefix was not removed: " + ctl.status)
            }

            // Review #668: a switch refused while material is read leaves the words of the
            // project on screen.
            ctl.addWord("prefixes", "TRAUM", "")
            if (ctl.materialAdd(base + "/material-karte") === "" || ctl.materialBusy === "") {
                return root.fail("no source is being read: " + ctl.status)
            }
            if (ctl.openProject(base + "/vfx-projekt")) {
                return root.fail("a switch while reading must be refused")
            }
            if (kind() === before) {
                return root.fail("a refused switch must keep the words")
            }
            root.reading = true
        }
    }
}
