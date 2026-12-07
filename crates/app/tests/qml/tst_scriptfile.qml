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
        function exportScriptFdx(path) {
            calls.push(["exportScriptFdx", path])
            return true
        }
        function exportScriptOsf(path) {
            calls.push(["exportScriptOsf", path])
            return true
        }
        function exportScriptFadein(path) {
            calls.push(["exportScriptFadein", path])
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
        { suffix: "fdx", pick: "script.fdxPick", filter: "script.fdxFilter", call: "exportScriptFdx",
          title: "Drehbuch als Final Draft speichern", name: "Final Draft (*.fdx)" },
        { suffix: "fadein", pick: "script.fadeInPick", filter: "script.fadeInFilter", call: "exportScriptFadein",
          title: "Drehbuch als Fade In speichern", name: "Fade In (*.fadein)" },
        { suffix: "osf", pick: "script.osfPick", filter: "script.osfFilter", call: "exportScriptOsf",
          title: "Drehbuch als Open Screenplay speichern", name: "Open Screenplay (*.osf)" }
    ]

    function init() {
        fake.calls = []
    }

    function make(format) {
        const dialog = createTemporaryObject(dialogComponent, tc, {
            suffix: format.suffix, pickKey: format.pick, filterKey: format.filter, exportCall: format.call
        })
        verify(dialog)
        return dialog
    }

    function test_it_asks_for_a_file_of_its_format() {
        for (const format of formats) {
            const dialog = make(format)

            compare(dialog.title, format.title)
            compare(dialog.nameFilters[0], format.name)
            compare(dialog.defaultSuffix, format.suffix)
        }
    }

    function test_the_chosen_file_goes_to_the_controller() {
        for (const format of formats) {
            fake.calls = []
            const dialog = make(format)

            verify(dialog.save("file:///work/Mein Drehbuch." + format.suffix))

            compare(fake.calls, [[format.call, "file:///work/Mein Drehbuch." + format.suffix]])
        }
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        for (const format of formats) {
            const dialog = make(format)

            compare(dialog.suggestion(), "file:///work/Wartburg." + format.suffix)
            dialog.save("file:///elsewhere/x." + format.suffix)

            compare(dialog.suggestion(), "file:///work/Wartburg." + format.suffix)
        }
    }
}
