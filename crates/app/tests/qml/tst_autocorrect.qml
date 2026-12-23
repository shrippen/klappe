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
        // A typed dot after two becomes "…".
        function scriptCorrect(text, at, typed) {
            asked.push(typed)
            return typed === "." && text.slice(at - 3, at) === "..."
                ? JSON.stringify({ from: at - 3, put: "…" }) : ""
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
}
