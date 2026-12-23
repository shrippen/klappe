import QtQuick
import Kante

// K-43: the stamp of a scene in the scene list, a word in a frame. It looks like a KanteChip
// without one's weight: a list makes one per row while it scrolls.
Rectangle {
    id: tag

    property string text: ""
    /// The word is cut.
    readonly property alias cut: word.truncated

    implicitWidth: Math.ceil(word.implicitWidth) + KanteStyle.unit(12)
    implicitHeight: word.implicitHeight + KanteStyle.unit(4)
    color: "transparent"
    border.width: 1
    border.color: KanteStyle.textColor

    Text {
        id: word
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(6)
        anchors.rightMargin: KanteStyle.unit(6)
        verticalAlignment: Text.AlignVCenter
        text: tag.text
        textFormat: Text.PlainText
        elide: Text.ElideRight
        color: KanteStyle.textColor
        font: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, false)
    }
}
