import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// Enter in the middle of a speech (K-32): it splits there, the second speech under the cue of
// the same figure, as one undo step. At the edges of the speech and with Shift it does not.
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

    /// Presses Enter as the text area passes it on; true when the flow took it.
    function enter(modifiers) {
        const event = { key: Qt.Key_Return, text: "\r", modifiers: modifiers || Qt.NoModifier,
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
            const start = "INT. SAAL - TAG\n\nANNA (V.O.) ^\n(leise)\nIch komme. Morgen."
            ctl.editScript(start)
            const speech = start.indexOf("Ich komme.")

            // Shift+Enter: left to the text area, which breaks the line.
            area.cursorPosition = speech + "Ich komme.".length
            if (root.enter(Qt.ShiftModifier) || area.text !== start) {
                return root.fail("Shift+Enter is a plain line break: " + JSON.stringify(area.text))
            }

            // The start and the end of the speech: no split.
            area.cursorPosition = speech
            if (root.enter() || area.text !== start) {
                return root.fail("Enter at the start of a speech splits: " + JSON.stringify(area.text))
            }
            area.cursorPosition = area.text.length
            root.enter()
            if (area.text !== start + "\n\n") {
                return root.fail("Enter at the end of a speech splits: " + JSON.stringify(area.text))
            }
            view.undoText()
            if (area.text !== start) {
                return root.fail("the end of the speech is one step: " + JSON.stringify(area.text))
            }

            // In the middle: the cue of the same figure, without the mark of a dual dialogue.
            area.cursorPosition = speech + "Ich komme.".length
            if (!root.enter()) {
                return root.fail("Enter in the middle of a speech is not taken")
            }
            const want = "INT. SAAL - TAG\n\nANNA (V.O.) ^\n(leise)\nIch komme.\n\nANNA (V.O.)\nMorgen."
            if (area.text !== want) {
                return root.fail("the speech is split: " + JSON.stringify(area.text))
            }
            if (area.text.slice(area.cursorPosition) !== "Morgen.") {
                return root.fail("the cursor is at the start of the second speech: " + area.cursorPosition)
            }

            // One step back.
            view.undoText()
            if (area.text !== start) {
                return root.fail("one step back joins the speech: " + JSON.stringify(area.text))
            }

            // An emoji counts two in the text area's columns: the cursor still lands in the speech.
            const emoji = "INT. SAAL - TAG\n\nANNA\n\uD83C\uDFAC Jaja"
            ctl.editScript(emoji)
            area.cursorPosition = emoji.length - 2
            if (!root.enter()) {
                return root.fail("Enter after an emoji is not taken")
            }
            if (area.text !== "INT. SAAL - TAG\n\nANNA\n\uD83C\uDFAC Ja\n\nANNA\nja"
                    || area.text.slice(area.cursorPosition) !== "ja") {
                return root.fail("the speech with an emoji is split: " + JSON.stringify(area.text))
            }
            Qt.exit(0)
        }
    }
}
