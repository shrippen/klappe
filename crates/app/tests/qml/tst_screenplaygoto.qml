import QtQuick
import QtTest
import "../../qml"

// Go to (K-48): the bar opens over the text, shows what the session found for the input, Enter
// goes there and closes, Esc closes without; it is the only card open.
TestCase {
    id: tc
    name: "ScreenplayGoto"
    width: 1000
    height: 600
    when: windowShown
    visible: true

    readonly property string book: "# Akt I\n\nINT. SAAL - TAG\n\nSie kommt an.\n\nEXT. HOF - NACHT\n\nEs regnet.\n"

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
            toolsSource: Qt.resolvedUrl("StubTools.qml")
        }
    }

    function init() {
        fake.scriptText = book
        fake.projectJson = "{}"
        fake.gotoAsked = []
        fake.gotoAnswers = {
            "2": { found: true, text: "scene 2", line: 6, page: 2 },
            "s 1": { found: true, text: "page 1", line: 0, page: 1 }
        }
        fake.pages = { pages: 2, breaks: [{ page: 2, label: "2", line: 6 }],
                       scenes: [{ line: 2, page: 1 }, { line: 6, page: 2 }] }
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        return view
    }

    function type(text) {
        for (const c of text) {
            keyClick(c)
        }
    }

    function test_the_bar_opens_with_a_field_and_a_hint() {
        const view = make()

        view.gotoBar.open()

        verify(view.gotoBar.visible)
        verify(view.gotoBar.field.activeFocus)
        compare(view.gotoBar.field.text, "")
        compare(view.gotoBar.field.placeholderText, de.t("goto.hint"))
        verify(!findChild(view, "previousGoto").visible)
        // Nothing typed, nothing said.
        verify(!findChild(view, "gotoAim").visible)
    }

    function test_the_place_shows_while_typing() {
        const view = make()
        view.gotoBar.open()

        keyClick("2")
        compare(findChild(view, "gotoAim").text, "scene 2")
        verify(findChild(view, "gotoAim").visible)

        // A reason stands where the place did.
        keyClick("9")
        compare(findChild(view, "gotoAim").text, "no 29")
        compare(fake.gotoAsked[fake.gotoAsked.length - 1], "29")
    }

    function test_enter_goes_there_and_closes() {
        const view = make()
        view.area.cursorPosition = 0
        view.gotoBar.open()
        type("2")

        keyClick(Qt.Key_Return)

        verify(!view.gotoBar.visible)
        compare(view.area.cursorPosition, book.indexOf("EXT. HOF"))
        verify(view.area.activeFocus)
    }

    function test_enter_without_a_place_keeps_the_bar() {
        const view = make()
        view.area.cursorPosition = 0
        view.gotoBar.open()
        type("9")

        keyClick(Qt.Key_Return)

        verify(view.gotoBar.visible)
        compare(view.area.cursorPosition, 0)
        compare(findChild(view, "gotoAim").text, "no 9")
    }

    function test_escape_closes_without_a_jump() {
        const view = make()
        view.area.cursorPosition = 0
        view.gotoBar.open()
        type("2")

        keyClick(Qt.Key_Escape)

        verify(!view.gotoBar.visible)
        compare(view.area.cursorPosition, 0)
        verify(view.area.activeFocus)
    }

    function test_a_page_goes_to_the_print_page() {
        const view = make()
        fake.gotoAnswers = { "s 2": { found: true, text: "page 2", line: 6, page: 2 } }
        view.showLayout("print")
        view.printView.sheet = { fontPt: 12, ascentPt: 10, pages: [0, 1, 2].map(i => ({ width: 595, height: 842, texts: [] })) }
        view.printView.positionViewAtBeginning()
        view.gotoBar.open()

        type("s 2")
        keyClick(Qt.Key_Return)

        compare(view.layout, "print")
        verify(!view.gotoBar.visible)
        compare(view.printView.indexAt(10, view.printView.contentY + 10), 2)
    }

    function test_it_closes_the_search_card() {
        const view = make()

        view.search.open()
        verify(view.search.visible)
        view.gotoBar.open()
        verify(view.gotoBar.visible)
        verify(!view.search.visible)

        view.lint.open()
        verify(view.lint.visible)
        verify(!view.gotoBar.visible)

        view.gotoBar.open()
        verify(!view.lint.visible)
        view.search.open()
        verify(!view.gotoBar.visible)
    }
}
