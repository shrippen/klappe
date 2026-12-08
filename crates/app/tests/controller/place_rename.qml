import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// A scripted location renamed in the list and the book (K-30): with the tick the headings
// follow in one undo step, without it only the list changes. The project is the test's own.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }

    readonly property string book: "INT. SÄNGERSAAL – TAG #1#\n\nAnna.\n\nEXT. HOF – NACHT #2#\n\nHund.\n\n"
                                   + "INNEN Sängersaal - NACHT #3#\n\nStille.\n"

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function places() {
        return JSON.parse(ctl.projectJson).places
    }

    function heads() {
        return ctl.scriptText.split("\n").filter(l => l.indexOf("#") >= 0)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.createProject(base + "/place-rename-test", "Nachtwache")) {
                return root.fail("project did not open: " + ctl.status)
            }
            ctl.editScript(root.book)
            if (!ctl.save()) {
                return root.fail("save failed: " + ctl.status)
            }
            const saal = root.places().find(p => p.name === "SÄNGERSAAL")
            if (!saal) {
                return root.fail("no place made: " + ctl.projectJson)
            }
            if (root.places().find(p => p.id === saal.id).headings !== 2) {
                return root.fail("the heads are not counted: " + ctl.projectJson)
            }

            // Without the tick: the list only.
            if (!ctl.editPlace(saal.id, "FESTSAAL", "[]", "", "")) {
                return root.fail("list rename refused: " + ctl.status)
            }
            if (root.heads()[0].indexOf("SÄNGERSAAL") < 0) {
                return root.fail("the list rename changed the book: " + root.heads())
            }
            ctl.undo()

            // With it: the book follows, the spellings are gone.
            if (!ctl.editPlaceInBook(saal.id, "FESTSAAL", "", "")) {
                return root.fail("book rename refused: " + ctl.status)
            }
            const heads = root.heads()
            if (heads[0] !== "INT. FESTSAAL – TAG #1#" || heads[1] !== "EXT. HOF – NACHT #2#"
                    || heads[2] !== "INNEN FESTSAAL - NACHT #3#") {
                return root.fail("the heads are not renamed: " + heads)
            }
            const renamed = root.places().find(p => p.id === saal.id)
            if (renamed.name !== "FESTSAAL" || renamed.variants.length !== 0) {
                return root.fail("the list is not renamed: " + JSON.stringify(renamed))
            }

            ctl.undo()
            if (root.heads()[0].indexOf("SÄNGERSAAL") < 0
                    || root.places().find(p => p.id === saal.id).name !== "SÄNGERSAAL") {
                return root.fail("one undo must take back the book and the list: " + root.heads())
            }

            Qt.exit(0)
        }
    }
}
