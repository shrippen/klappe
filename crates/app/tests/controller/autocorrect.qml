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
