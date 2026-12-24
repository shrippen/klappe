import QtQuick
import QtTest
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// K-25 with the real controller and the native helpers: typed keys are corrected, a paste is
// not, Ctrl+Z gives back what was typed, and a rule switched off leaves the key as it is.
Window {
    id: root

    width: 1000
    height: 600
    visible: true

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }
    ScreenplayView {
        id: view
        anchors.fill: parent
        texts: texts
        controller: ctl
    }
    TestEvent { id: events }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function type(text) {
        for (const key of text) {
            events.keyClickChar(key, Qt.NoModifier, -1)
        }
    }

    function start(text) {
        view.doc.load(text)
        view.tools.forget()
        view.area.forceActiveFocus()
        view.doc.setCursor(text.length)
    }

    function expect(what, want) {
        const got = view.doc.read()
        if (got !== want || view.area.text !== want) {
            fail(what + ": " + JSON.stringify(got) + " instead of " + JSON.stringify(want))
            return false
        }
        return true
    }

    // Ctrl+Z (`back` > 0) or forward again, then `keys`: the cursor must be behind the word.
    function step(back, keys) {
        for (let i = 0; i < Math.abs(back); i++) {
            if (back > 0) {
                view.undoText()
            } else {
                view.redoText()
            }
        }
        type(keys)
    }

    // The cursor after steps back and again, also after Enter in a speech.
    function cursorHolds() {
        start("")
        type("DIe Uhr")
        step(2, "x")
        if (!expect("typing after two steps back", "DIe x")) {
            return false
        }

        start("")
        type("DIe ")
        step(1, "")
        step(-1, "U")
        if (!expect("typing after a step again", "Die U")) {
            return false
        }

        const speech = "INT. SAAL - TAG\n\nANNA\n"
        start(speech)
        type("DIe")
        events.keyClick(Qt.Key_Return, Qt.NoModifier, -1)
        step(2, "")
        if (!expect("two steps back over Enter", speech + "DIe") || view.doc.cursor !== speech.length + 3) {
            fail("cursor after Enter and undo: " + view.doc.cursor)
            return false
        }
        return true
    }

    // A word put in before a space keeps its distance to the next one.
    function wordFits() {
        start("ein Wort")
        view.doc.setCursor(3)
        type(" neues")
        return expect("a word between two", "ein neues Wort")
    }

    // A doubled space is taken out again; both steps are in the history, the second as typed.
    function spaceHolds() {
        start("ein Wort")
        view.doc.setCursor(4)
        type(" ")
        if (!expect("a doubled space", "ein Wort")) {
            return false
        }
        view.undoText()
        return expect("undo of the doubled space", "ein  Wort")
    }

    // A closing quote changes one typed far before it; Ctrl+Z gives that back too.
    function quotationHolds(german) {
        const word = german ? "Raus" : "Em"
        const open = german ? "‚" : "‘"
        const close = german ? "‘" : "’"
        const before = "x\n\n"

        start(before)
        type("so '" + word + "!'")
        if (!expect("a quotation like a short word", before + "so " + open + word + "!" + close)) {
            return false
        }
        view.undoText()
        return expect("undo of the reopened quote", before + "so ’" + word + "!'")
    }

    // A line that turns out to be action is corrected from its start, in one step.
    function actionHolds(german) {
        const open = german ? "„" : "“"
        const close = german ? "“" : "”"
        const before = "x\n\n"

        start(before)
        type("ANNA \"d")
        if (!expect("the typed start follows", before + "ANNA " + open + "d")) {
            return false
        }
        view.undoText()
        if (!expect("undo gives back the typed start", before + "ANNA \"d")) {
            return false
        }
        view.redoText()
        type("ie Katze\" kommt.")
        return expect("an action line behind a name", before + "ANNA " + open + "die Katze" + close + " kommt.")
    }

    // A cue opened with Enter and Tab stays as typed.
    function cueHolds() {
        // The last one has a small letter behind the extension, which no rule of the text
        // alone can tell from action.
        const rows = [["\"no\" dr. 'x'", "\"NO\" DR. 'X'"],
                      ["dr. \"no\" (leise)", "DR. \"NO\" (leise)"],
                      ["mann -- alt (off)", "MANN -- ALT (off)"],
                      ["dr. \"no\" (leise) x", "DR. \"NO\" (leise) x"]]

        for (const [keys, want] of rows) {
            start("x")
            events.keyClick(Qt.Key_Return, Qt.NoModifier, -1)
            events.keyClick(Qt.Key_Tab, Qt.NoModifier, -1)
            type(keys)
            const got = view.doc.read()
            if (!got.endsWith("\n" + want)) {
                fail("a cue opened with Tab: " + JSON.stringify(got))
                return false
            }
        }
        return true
    }

    // What was pasted, or typed before a Backspace, stays; what closes it stays like it.
    function interruptionHolds() {
        const before = "x\n\n"

        view.tools.copy("ANNA \"")
        start(before)
        events.keyClick(Qt.Key_V, Qt.ControlModifier, -1)
        type("die\" kommt.")
        if (!expect("behind a paste", before + "ANNA \"die\" kommt.")) {
            return false
        }

        start(before)
        type("ANNA \"X")
        events.keyClick(Qt.Key_Backspace, Qt.NoModifier, -1)
        type("die\" kommt.")
        return expect("behind Backspace", before + "ANNA \"die\" kommt.")
    }

    function run() {
        const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
        if (!ctl.openProject(example)) {
            return fail("project did not open")
        }
        const german = JSON.parse(ctl.projectJson).script.language === "de"
        const open = german ? "„" : "“"
        const close = german ? "“" : "”"

        start("")
        type("a \"b\"")
        if (!expect("quotes", "a " + open + "b" + close)) {
            return
        }
        view.undoText()
        if (!expect("undo gives back the typed quote", "a " + open + "b\"")) {
            return
        }
        type("c")
        if (!expect("an undone quote stays", "a " + open + "b\"c")) {
            return
        }

        start("")
        type("DIe ")
        view.undoText()
        if (!expect("undo of the capitals", "DIe ") || view.doc.cursor !== 4) {
            return fail("cursor after undo: " + view.doc.cursor)
        }

        start("")
        type("DIe")
        events.keyClick(Qt.Key_Return, Qt.NoModifier, -1)
        if (!view.doc.read().startsWith("Die\n")) {
            return fail("Enter does not end the word: " + JSON.stringify(view.doc.read()))
        }

        start("")
        view.tools.copy("\"x...\"")
        events.keyClick(Qt.Key_V, Qt.ControlModifier, -1)
        if (!expect("a paste stays as it is", "\"x...\"")) {
            return
        }
        view.tools.copy("\"")
        start("")
        events.keyClick(Qt.Key_V, Qt.ControlModifier, -1)
        if (!expect("a pasted character stays", "\"")) {
            return
        }

        if (!cursorHolds() || !wordFits() || !spaceHolds() || !quotationHolds(german)
                || !actionHolds(german) || !interruptionHolds() || !cueHolds()) {
            return
        }

        start("INT. SAAL - TAG\n\n")
        type("DR. \"NO\"")
        if (!expect("a new cue stays", "INT. SAAL - TAG\n\nDR. \"NO\"")) {
            return
        }

        if (!ctl.setAutocorrect("ellipsis", false)
                || JSON.parse(ctl.projectJson).script.autocorrect.ellipsis !== false) {
            return fail("the rule is not switched off")
        }
        start("")
        type("a...")
        if (!expect("a rule switched off", "a...")) {
            return
        }

        Qt.exit(0)
    }

    Timer {
        interval: 100
        running: true
        onTriggered: root.run()
    }
}
