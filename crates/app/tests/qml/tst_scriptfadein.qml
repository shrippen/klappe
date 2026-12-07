import QtQuick
import QtTest
import "../../qml"

// ScriptFadeInDialog (K-07): the file dialog for the screenplay as Fade In. The file dialog
// is the platform's; the tests hand it the chosen file with `save`.
TestCase {
    id: tc
    name: "ScriptFadeInDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property var calls: []

        function scriptFile(extension) { return "file:///work/Wartburg." + extension }
        function exportScriptFadein(path) {
            calls.push(["exportScriptFadein", path])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ScriptFadeInDialog {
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

    function test_it_asks_for_a_fade_in_file() {
        const dialog = make()

        compare(dialog.title, "Drehbuch als Fade In speichern")
        compare(dialog.nameFilters[0], "Fade In (*.fadein)")
        compare(dialog.defaultSuffix, "fadein")
    }

    function test_the_chosen_file_goes_to_the_controller() {
        const dialog = make()

        verify(dialog.save("file:///work/Mein Drehbuch.fadein"))

        compare(fake.calls, [["exportScriptFadein", "file:///work/Mein Drehbuch.fadein"]])
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        const dialog = make()

        compare(dialog.suggestion(), "file:///work/Wartburg.fadein")
        dialog.save("file:///elsewhere/x.fadein")

        compare(dialog.suggestion(), "file:///work/Wartburg.fadein")
    }
}
