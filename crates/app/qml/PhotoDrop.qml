import QtQuick
import QtQuick.Controls as QQC2
import Kante

// Where image files are dropped: a frame that lights up, with `hint` in the middle.
DropArea {
    id: area

    property string hint: ""

    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.width: area.containsDrag ? 2 : 1
        border.color: area.containsDrag ? KanteStyle.focusColor : KanteStyle.mutedTextColor
    }
    QQC2.Label {
        anchors.fill: parent
        wrapMode: Text.Wrap
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        color: KanteStyle.mutedTextColor
        text: area.hint
    }
}
