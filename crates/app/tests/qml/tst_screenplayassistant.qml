import QtQuick
import QtTest
import "../../qml"

// D-65: an assistant's change of the screenplay is made in the editor. It shows in the text,
// goes to the controller at once, is a step of the editor's history of its own, and Ctrl+Z
// in the text takes it back. An editor that holds another text than the controller changes
// nothing.
TestCase {
    id: tc
    name: "ScreenplayAssistant"
    width: 1000
    height: 600
    when: windowShown
    visible: true

    readonly property string book: "INT. SAAL - TAG\n\nSie kommt an.\n\nEXT. HOF - NACHT\n"
    readonly property string line: "Sie kommt an."
    readonly property string changed: "INT. SAAL - TAG\n\nSie geht.\n\nEXT. HOF - NACHT\n"

    ScreenplayFake { id: fake }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        ScreenplayView {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
            debounceMs: 50
            layoutRestMs: 200
            toolsSource: Qt.resolvedUrl("HistoryTools.qml")
        }
    }

    function init() {
        fake.scriptText = book
        fake.projectJson = JSON.stringify({ scenes: [] })
        fake.sceneId = ""
        fake.selected = []
        fake.edits = []
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        tryVerify(() => view.tools !== null)
        return view
    }

    // Where the line stands in the book, as the controller counts it.
    function lineAt() {
        return book.indexOf(line)
    }

    function test_the_change_lands_in_the_editor_and_the_controller() {
        const view = make()

        view.assistantEdit(lineAt(), lineAt() + line.length, "Sie geht.")

        compare(view.doc.read(), changed)
        compare(view.area.text, changed)
        compare(fake.edits, [changed])
        compare(view.doc.cursor, lineAt() + "Sie geht.".length)
    }

    function test_ctrl_z_takes_the_change_back() {
        const view = make()
        view.assistantEdit(lineAt(), lineAt() + line.length, "Sie geht.")
        compare(view.tools.steps.length, 1)
        verify(view.tools.seals >= 2)

        view.area.forceActiveFocus()
        keySequence(StandardKey.Undo)

        compare(view.doc.read(), book)
        compare(view.area.text, book)
        tryCompare(fake, "scriptText", book)
    }

    function test_an_editor_with_another_text_changes_nothing() {
        const view = make()
        // The controller's text moved on without the editor (no load came yet).
        fake.edits = []
        const other = book + "\nEs regnet.\n"
        view.doc.load(other)

        view.assistantEdit(lineAt(), lineAt() + line.length, "Sie geht.")

        compare(view.doc.read(), other)
        compare(fake.edits.length, 0)
    }
}
