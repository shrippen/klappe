import QtQuick
import QtTest
import "../../qml"

// DeviceNotice: this machine's id was made anew; the note stays until the user closes it.
TestCase {
    id: tc
    name: "DeviceNotice"
    width: 400
    height: 300
    when: windowShown
    visible: true

    readonly property string note: "Gerätekennung war unbrauchbar, neue angelegt; alte Datei: /home/anna/.config/klappe/geraet.unbrauchbar"

    QtObject {
        id: fake
        property string deviceNotice: ""
    }

    Component {
        id: noticeComponent
        DeviceNotice {
            width: 360
            controller: fake
        }
    }

    function test_the_note_stays_until_it_is_closed() {
        fake.deviceNotice = ""
        const notice = createTemporaryObject(noticeComponent, tc)
        verify(notice)
        verify(!notice.visible)

        fake.deviceNotice = note
        verify(notice.visible)
        compare(notice.text, note)

        notice.dismissed()
        compare(fake.deviceNotice, "")
        verify(!notice.visible)
    }
}
