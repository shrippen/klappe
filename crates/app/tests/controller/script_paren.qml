import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// `(` at the start of a speech (K-26): on the empty dialogue line it opens a parenthetical as Tab
// does, `()` with the cursor between, and one step back takes it away. In the middle of a speech,
// on an action line and on an empty action line it stays a character for the text area.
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

    function type(text) {
        for (const c of text) {
            const at = view.area.cursorPosition
            view.area.insert(at, c)
            view.area.cursorPosition = at + 1
        }
    }

    /// Presses `(` as the text area passes it on; true when the flow took it.
    function paren(modifiers) {
        const event = { key: Qt.Key_ParenLeft, text: "(", modifiers: modifiers || Qt.NoModifier,
                        accepted: false, matches: () => false }
        view.keyPressed(event)
        return event.accepted
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            const area = view.area
            const flow = view.flow
            ctl.editScript("INT. SAAL - TAG\n\nSie kommt an.")

            // An action line, and the empty action line after it: a plain character.
            area.cursorPosition = area.text.length
            if (root.paren()) {
                return root.fail("( on an action line is taken")
            }
            area.cursorPosition = "INT. SAAL - TAG".length
            flow.enter()
            if (root.paren()) {
                return root.fail("( on an empty action line is taken")
            }

            // The cue, and its speech.
            flow.tab()
            root.type("anna")
            if (root.paren()) {
                return root.fail("( on a cue is taken")
            }
            if (!flow.enter() || flow.shown[flow.pendingLine] !== "d") {
                return root.fail("Enter after a cue opens the dialogue: " + flow.shown)
            }
            const opened = area.text
            const line = flow.pendingLine

            if (root.paren(Qt.ControlModifier)) {
                return root.fail("Ctrl+( is taken")
            }
            if (!root.paren(Qt.ShiftModifier)) {
                return root.fail("( at the start of a speech is not taken")
            }
            if (area.text.split("\n")[line] !== "()" || area.text.slice(area.cursorPosition - 1, area.cursorPosition + 1) !== "()") {
                return root.fail("( makes () with the cursor between: " + JSON.stringify(area.text))
            }
            if (flow.pendingKind !== flow.letters.parenthetical) {
                return root.fail("the line is a parenthetical: " + flow.pendingKind)
            }
            view.undoText()
            if (area.text !== opened) {
                return root.fail("one step back takes the ( away: " + JSON.stringify(area.text))
            }

            // In the middle of a speech: a plain character.
            area.cursorPosition = area.text.length
            root.type("Hallo")
            flow.pendingLine = -1
            if (root.paren()) {
                return root.fail("( in the middle of a speech is taken")
            }
            Qt.exit(0)
        }
    }
}
