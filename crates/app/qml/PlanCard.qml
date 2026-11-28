import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// A card of a tool over the plan (the length of the scale, the text of a note, a typed measure): a
// row of a label, a field and a button at the bottom, centred in the plan's free area and above its
// controls. It is as wide as its row wants but never wider than the free area: the field shrinks,
// the label and the button stay whole.
KanteCard {
    id: card

    /// The plan's free area (PlanArea `freeArea`): what the floating columns leave.
    required property Item free
    /// The space under the card, in px (the plan's controls).
    property real lift: Kirigami.Units.largeSpacing
    default property alias content: row.data

    readonly property real pad: Kirigami.Units.largeSpacing

    anchors.horizontalCenter: free.horizontalCenter
    anchors.bottom: parent.bottom
    anchors.bottomMargin: lift
    implicitWidth: row.implicitWidth + 2 * pad
    implicitHeight: row.implicitHeight + 2 * pad
    width: Math.min(implicitWidth, Math.max(0, free.width - 2 * pad))

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: card.pad
        spacing: Kirigami.Units.smallSpacing
    }
}
