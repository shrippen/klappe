import QtQuick
import QtTest
import "../../qml"

// The photos of a shooting location: the file dialog is a window of its own and hands the
// keyboard back, else the shortcuts stay dead after it.
TestCase {
    id: tc
    name: "LocationPhotos"
    width: 600
    height: 500
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: photosComponent
        LocationPhotos {
            width: 500
            texts: de
            controller: fake
            location: ({ id: "saal", name: "Saal", photos: [] })
        }
    }

    function test_the_file_dialog_hands_the_keyboard_back() {
        const section = createTemporaryObject(photosComponent, tc)
        verify(section)

        findChild(section, "addPhotos").clicked()
        const picker = findChild(section, "picker")
        verify(picker)
        compare(picker.returnTo, tc.Window.window)
        picker.close()

        tryCompare(tc.Window.window, "active", true)
    }
}
