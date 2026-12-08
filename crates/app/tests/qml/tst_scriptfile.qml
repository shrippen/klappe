import QtQuick
import QtTest
import "../../qml"

// ScriptFileDialog (DB-72, K-07): the file dialog for the screenplay as a file of another
// program. The file dialog is the platform's; the tests hand it the chosen file with `save`.
TestCase {
    id: tc
    name: "ScriptFileDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property var calls: []

        function scriptFile(extension) { return "file:///work/Wartburg." + extension }
        function exportScriptFile(format, path) {
            calls.push(["exportScriptFile", format, path])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptFileDialog {
            texts: de
            controller: fake
        }
    }

    readonly property var formats: [
        { id: "fdx", extension: "fdx",
          title: "Drehbuch als Final Draft speichern", name: "Final Draft (*.fdx)" },
        { id: "fadeIn", extension: "fadein",
          title: "Drehbuch als Fade In speichern", name: "Fade In (*.fadein)" },
        { id: "osf", extension: "osf",
          title: "Drehbuch als Open Screenplay speichern", name: "Open Screenplay (*.osf)" }
    ]

    function init() {
        fake.calls = []
    }

    function make(format) {
        const dialog = createTemporaryObject(dialogComponent, tc, {
            format: { id: format.id, extension: format.extension }
        })
        verify(dialog)
        return dialog
    }

    function test_it_asks_for_a_file_of_its_format() {
        for (const format of formats) {
            const dialog = make(format)

            compare(dialog.title, format.title)
            compare(dialog.nameFilters[0], format.name)
            compare(dialog.defaultSuffix, format.extension)
        }
    }

    function test_the_chosen_file_goes_to_the_controller() {
        for (const format of formats) {
            fake.calls = []
            const dialog = make(format)

            verify(dialog.save("file:///work/Mein Drehbuch." + format.extension))

            compare(fake.calls, [["exportScriptFile", format.id, "file:///work/Mein Drehbuch." + format.extension]])
        }
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        for (const format of formats) {
            const dialog = make(format)

            compare(dialog.suggestion(), "file:///work/Wartburg." + format.extension)
            dialog.save("file:///elsewhere/x." + format.extension)

            compare(dialog.suggestion(), "file:///work/Wartburg." + format.extension)
        }
    }
}
