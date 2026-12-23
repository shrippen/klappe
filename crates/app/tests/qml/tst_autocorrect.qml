import QtQuick
import QtTest
import "../../qml"

// K-25 in the editor: only what a key typed goes to the correction, the correction is a step of
// its own, and the switches of the setup reach the controller. What is corrected is `script/`'s
// (autocorrect_tests.rs); the real keys are tested in controller/autocorrect.qml.
TestCase {
    id: tc
    name: "Autocorrect"
    width: 800
    height: 600
    when: windowShown
    visible: true

    ScreenplayFake {
        id: fake
        property var asked: []
        property var places: []
        // A typed dot after two becomes "…", "DIe" before a blank or Enter "Die".
        function scriptCorrect(text, at, typed) {
            asked.push(typed)
            places.push(at)
            if (typed === "." && text.slice(at - 3, at) === "...") {
                return JSON.stringify({ from: at - 3, put: "…" })
            }
            return text.slice(at - 4, at - 1) === "DIe"
                ? JSON.stringify({ from: at - 3, put: "ie" + typed }) : ""
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        ScreenplayView {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
            toolsSource: Qt.resolvedUrl("TypingTools.qml")
        }
    }

    function init() {
        fake.scriptText = "a.."
        fake.projectJson = JSON.stringify({ scenes: [] })
        fake.edits = []
        fake.asked = []
        fake.places = []
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        tryVerify(() => view.tools !== null)
        view.area.forceActiveFocus()
        view.area.cursorPosition = 3
        return view
    }

    function put(view, key, typed) {
        view.tools.typed = typed
        view.area.insert(view.area.cursorPosition, key)
    }

    function test_a_typed_key_is_corrected_and_undone_alone() {
        const view = make()

        put(view, ".", ".")

        compare(view.doc.read(), "a…")
        compare(view.area.text, "a…")
        compare(view.doc.cursor, 2)

        view.undoText()
        compare(view.doc.read(), "a...")
        compare(view.doc.cursor, 4)
        compare(fake.asked, ["."])
    }

    function test_a_paste_is_not() {
        const view = make()

        put(view, ".", "")

        compare(view.doc.read(), "a...")
        compare(fake.asked, [])
    }

    function start(text, at) {
        fake.scriptText = text
        const view = make()
        view.area.cursorPosition = at
        return view
    }

    function type(view, keys) {
        for (const key of keys) {
            put(view, key, key)
        }
    }

    // The text and the cursor after a step back ("u") or again ("r").
    function steps(view, rows) {
        for (const [way, text, cursor] of rows) {
            if (way === "u") {
                view.undoText()
            } else {
                view.redoText()
            }
            compare(view.doc.read(), text, way)
            compare(view.doc.cursor, cursor, way + " " + text)
        }
    }

    function test_undo_and_redo_keep_the_cursor_behind_the_word() {
        const view = start("", 0)

        type(view, "DIe U")

        compare(view.doc.read(), "Die U")
        steps(view, [["u", "Die ", 4], ["u", "DIe ", 4], ["r", "Die ", 4], ["u", "DIe ", 4],
                     ["r", "Die ", 4], ["r", "Die U", 5], ["u", "Die ", 4], ["u", "DIe ", 4]])
    }

    function test_undo_after_enter_keeps_the_cursor_behind_the_word() {
        const view = start("", 0)
        type(view, "DIe")

        keyClick(Qt.Key_Return)

        compare(view.doc.read(), "Die\n")
        steps(view, [["u", "Die", 3], ["u", "DIe", 3], ["r", "Die", 3], ["r", "Die\n", 4],
                     ["u", "Die", 3], ["u", "DIe", 3]])
    }

    // Two blanks look alike: the typed one is where the cursor says, not where the texts differ.
    function test_a_blank_typed_before_a_blank_is_placed_by_the_cursor() {
        const view = start("ein Wort", 3)

        put(view, " ", " ")

        compare(fake.places, [4])
    }
}
