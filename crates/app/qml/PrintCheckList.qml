pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// A list to tick in the print dialog, as high as its rows up to `maxHeight`, then it scrolls
// and follows the keyboard focus. A row may carry a colour (the highlight of a figure).
KanteScrollArea {
    id: list

    /// `{ name, text }` each.
    property var rows: []
    property var ticked: []
    /// `name` to its colour, "" for none; null: rows have no colours.
    property var colorOf: null
    readonly property int maxHeight: Kirigami.Units.gridUnit * 9
    signal toggled(string name, bool on)

    implicitHeight: Math.min(column.implicitHeight, maxHeight)
    Accessible.role: Accessible.List

    KanteFocusFollow {
        // The area has no property for its Flickable; it is its first child.
        flickable: list.children[0] as Flickable
    }

    ColumnLayout {
        id: column
        width: parent.width
        spacing: 0

        Repeater {
            model: list.rows

            RowLayout {
                id: row
                required property var modelData
                required property int index

                Layout.fillWidth: true

                QQC2.CheckBox {
                    id: box
                    objectName: "tick." + row.index
                    Layout.fillWidth: true
                    text: row.modelData.text
                    checked: list.ticked.includes(row.modelData.name)
                    onToggled: {
                        list.toggled(row.modelData.name, checked)
                        checked = Qt.binding(() => list.ticked.includes(row.modelData.name))
                    }

                    KanteCheckSkin {
                        control: box
                        shape: KanteCheckSkin.Shape.Box
                    }
                }
                KanteSwatch {
                    readonly property string shade: list.colorOf ? list.colorOf(row.modelData.name) : ""

                    objectName: "swatch." + row.index
                    visible: list.colorOf !== null
                    // Keeps its room while unticked.
                    opacity: shade === "" ? 0 : 1
                    size: KanteSwatch.Size.Small
                    swatchColor: shade === "" ? KanteStyle.cardColor : shade
                }
            }
        }
    }
}
