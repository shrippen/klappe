import QtQuick
import QtQuick.Controls as QQC2
import Kante

// A photo small in its frame; a click shows it large. A file that is gone or damaged says so.
QQC2.AbstractButton {
    id: thumb

    /// The photo as a `file://` URL, and what to say when it cannot be read.
    property string source: ""
    property string gone: ""
    property real size: 0

    implicitWidth: size
    implicitHeight: size

    contentItem: Image {
        id: picture
        objectName: "picture"
        source: thumb.source
        sourceSize.width: thumb.size * 2
        fillMode: Image.PreserveAspectFit
        asynchronous: true
    }
    background: Rectangle {
        color: KanteStyle.backgroundColor
        border.width: thumb.visualFocus ? 2 : 1
        border.color: thumb.visualFocus ? KanteStyle.focusColor : KanteStyle.mutedTextColor
    }

    QQC2.Label {
        anchors.fill: parent
        visible: picture.status === Image.Error
        wrapMode: Text.Wrap
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        text: thumb.gone
    }
}
