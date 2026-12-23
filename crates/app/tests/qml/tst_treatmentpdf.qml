import QtQuick
import QtTest
import "../../qml"

// TreatmentPdfDialog (K-18): the paper, then the file.
TestCase {
    name: "TreatmentPdfDialog"
    when: windowShown
    visible: true

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        TreatmentPdfDialog {
            texts: de
            controller: null
        }
    }

    function test_the_file_dialog_names_the_treatment() {
        const dialog = createTemporaryObject(dialogComponent, this)
        verify(dialog)

        compare(findChild(dialog, "files").title, "Treatment als PDF speichern")
    }
}
