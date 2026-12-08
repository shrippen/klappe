import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// Go to (K-48) with the real controller and text tools: the bar asks the session, shows the
// place or the reason, and Enter puts the cursor at the scene's heading, the page's first line
// or the scene a minute lies in (where the lengths add up is `services/`'s test). The texts are those of the run's language: CI runs English.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }
    ScreenplayView {
        id: view
        width: 1200
        height: 800
        texts: texts
        controller: ctl
        debounceMs: 50
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    readonly property string book: "INT. SAAL - TAG #1#\n\nSie kommt an.\n\nEXT. HOF - NACHT #2A#\n\nEs regnet.\n"

    /// Types `input` into the bar and returns what it shows below.
    function ask(input) {
        view.gotoBar.field.text = input
        view.gotoBar.read()

        return view.gotoBar.aim.text
    }

    function shows(input, expected) {
        const got = root.ask(input)
        if (got !== expected) {
            root.fail("'" + input + "' shows '" + got + "', not '" + expected + "'")
            return false
        }

        return true
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            ctl.editScript(root.book)
            const area = view.area
            const bar = view.gotoBar
            area.cursorPosition = 0

            bar.open()
            if (!bar.visible) {
                return root.fail("the bar opens")
            }

            if (!root.shows("2a", texts.t("goto.scene", { scene: "2A", heading: "EXT. HOF - NACHT" }))
                    || !root.shows("S. 1", texts.t("goto.pageScene", { page: 1, scene: "1" }))
                    || !root.shows("0:01", texts.t("goto.minute", { minute: "0:01", scene: "1" }))
                    || !root.shows("99", texts.t("goto.noScene", { scene: "99" }))
                    || !root.shows("hallo", texts.t("goto.unclear"))
                    || !root.shows("", "")) {
                return
            }

            // A place that does not exist keeps the bar and the cursor.
            root.ask("99")
            bar.jump()
            if (!bar.visible || area.cursorPosition !== 0) {
                return root.fail("no place, no jump: " + area.cursorPosition)
            }

            // Enter goes to the heading of scene 2A and closes the bar.
            root.ask("2A")
            bar.jump()
            if (bar.visible || area.cursorPosition !== root.book.indexOf("EXT. HOF")) {
                return root.fail("jump to a scene: " + area.cursorPosition + " " + bar.visible)
            }

            // The first page starts at the top.
            bar.open()
            root.ask("page 1")
            bar.jump()
            if (area.cursorPosition !== 0) {
                return root.fail("jump to a page: " + area.cursorPosition)
            }

            // The first second lies in the first scene, which the cursor already stands at: it
            // moves off to the second scene first, so the jump is seen.
            area.cursorPosition = root.book.indexOf("EXT. HOF")
            bar.open()
            root.ask("0:01")
            bar.jump()
            if (area.cursorPosition !== 0) {
                return root.fail("jump to a minute: " + area.cursorPosition)
            }
            Qt.exit(0)
        }
    }
}
