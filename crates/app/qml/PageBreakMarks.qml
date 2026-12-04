import QtQuick
import QtQuick.Controls as QQC2
import Kante

// The page breaks of the last layout in the screenplay's text (DB-30): a thin line above the first
// line of each page, the page number at its right end. They sit on the text (`area`, the parent of
// the delegates) and move nothing; `contentHeight` and `width` re-place them when the lines wrap anew.
Repeater {
    id: repeater

    required property var area
    required property var doc
    required property var texts
    /// `{ at }` per break: the source position of the page's first line (`breakMarks`).
    property var marks: []
    property bool stale: false

    delegate: Item {
        required property var modelData
        required property int index
        readonly property int at: index < repeater.marks.length ? repeater.marks[index].at : -1
        objectName: "pageBreak." + modelData.label
        visible: at >= 0
        readonly property real lineTop: repeater.area.contentHeight >= 0 && repeater.area.width > 0
            ? repeater.doc.rectOf(at).y : 0
        x: repeater.area.leftPadding
        y: lineTop - height
        width: repeater.area.width - repeater.area.leftPadding - repeater.area.rightPadding
        height: pageNumber.implicitHeight
        opacity: repeater.stale ? KanteStyle.dimOpacity : 1

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: KanteStyle.borderWidth
            color: KanteStyle.ruleColor
        }
        QQC2.Label {
            id: pageNumber
            objectName: "pageNumber." + modelData.label
            anchors.right: parent.right
            text: modelData.label + "."
            color: KanteStyle.mutedTextColor
            font: KanteStyle.smallFont
            Accessible.name: repeater.texts.t("screenplay.pageNumber", { page: modelData.label })
        }
    }
}
