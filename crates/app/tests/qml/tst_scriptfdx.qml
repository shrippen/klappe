import QtQuick
import QtTest
import "../../qml"

// ScriptFdxDialog (DB-72): the file dialog for the screenplay as Final Draft. The file dialog
// is the platform's; the tests hand it the chosen file with `save`.
TestCase {
    id: tc
    name: "ScriptFdxDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property var calls: []

        function scriptFile(extension) { return "file:///work/Wartburg." + extension }
        function exportScriptFdx(path) {
            calls.push(["exportScriptFdx", path])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptFdxDialog {
            texts: de
            controller: fake
        }
    }

    function init() {
        fake.calls = []
    }

    function make() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        verify(dialog)
        return dialog
    }

    function test_it_asks_for_a_final_draft_file() {
        const dialog = make()

        compare(dialog.title, "Drehbuch als Final Draft speichern")
        compare(dialog.nameFilters[0], "Final Draft (*.fdx)")
        compare(dialog.defaultSuffix, "fdx")
    }

    function test_the_chosen_file_goes_to_the_controller() {
        const dialog = make()

        verify(dialog.save("file:///work/Mein Drehbuch.fdx"))

        compare(fake.calls, [["exportScriptFdx", "file:///work/Mein Drehbuch.fdx"]])
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        const dialog = make()

        compare(dialog.suggestion(), "file:///work/Wartburg.fdx")
        dialog.save("file:///elsewhere/x.fdx")

        compare(dialog.suggestion(), "file:///work/Wartburg.fdx")
    }
}
