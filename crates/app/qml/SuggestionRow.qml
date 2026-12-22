import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// A suggestion of the scene sheet, not the sheet's yet: a dimmed chip (Kante has no dashed one)
// that ✓ takes and × turns down. The keyboard reaches both: Delete on the chip, Space on ✓.
RowLayout {
    id: row

    property alias text: chip.text
    property alias chipColor: chip.chipColor
    property alias toolTip: chip.toolTip
    property alias removeText: chip.removeText
    /// What a screen reader calls ✓.
    property string takeName: ""
    signal taken()
    signal excluded()

    spacing: Kirigami.Units.smallSpacing

    KanteChip {
        id: chip
        objectName: "suggestionChip"
        opacity: KanteStyle.dimOpacity
        removable: true
        interactive: false
        activeFocusOnTab: true
        onRemoveRequested: row.excluded()
    }
    KanteButton {
        objectName: "take"
        size: KanteButton.Size.Small
        text: "✓"
        Accessible.name: row.takeName
        onClicked: row.taken()
    }
}
