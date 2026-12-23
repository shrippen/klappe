import QtQuick
import QtTest
import "../../qml"

// ScriptWordDialog (K-13): numbers and notes, then the file. The file dialog is the platform's;
// the tests hand it the chosen file with `save`.
TestCase {
    id: tc
    name: "ScriptWordDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property var calls: []
        property string status: ""

        function clearStatus() {}
        function scriptFile(extension) { return "file:///work/Wartburg." + extension }
        function exportScriptWord(numbers, notes, path) {
            calls.push(["exportScriptWord", numbers, notes, path])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptWordDialog {
            texts: de
            controller: fake
        }
    }

    function init() {
        fake.calls = []
    }

    function test_numbers_are_on_and_notes_off() {
        const dialog = createTemporaryObject(dialogComponent, tc)

        dialog.save("file:///work/a.docx")

        compare(fake.calls, [["exportScriptWord", "shown", "left", "file:///work/a.docx"]])
    }

    function test_the_switches_go_to_the_controller() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.request()
        tryCompare(dialog, "opened", true)

        mouseClick(findChild(dialog.contentItem, "numbers"))
        mouseClick(findChild(dialog.contentItem, "comments"))
        dialog.save("file:///work/a.docx")

        compare(fake.calls, [["exportScriptWord", "hidden", "comments", "file:///work/a.docx"]])
        compare(dialog.suggestion(), "file:///work/Wartburg.docx")
        dialog.close()
    }
}
