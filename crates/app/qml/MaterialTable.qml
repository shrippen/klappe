import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-68: the middle column of the material module. The recordings of the chosen filter as a
// table: a mark for what needs a look ("!" when a file is gone, "?" when Klappe has a suggestion),
// when it was recorded, name, role, scene, shot, take, length and the number of files. The mark
// comes first, so it shows when the table scrolls sideways. A click picks the recording.
//
//     Aufgenommen        Name        Rolle      Szene Shot  Take Länge Dateien
//  ?  2026-05-01 10:02   C0001.NEV   Hauptshot  12    12.3  1    1:05  2
//  !  2026-05-01 10:09   D0001.MP4   Ausschuss  –     –     –    0:41  1
ColumnLayout {
    id: table

    required property var texts
    /// The recordings to show, in order (`MaterialData.rows`).
    property var rows: []
    /// The id of the recording the right column shows.
    property string currentId: ""

    /// A row was clicked.
    signal picked(string id)

    readonly property real _unit: Kirigami.Units.gridUnit
    /// The width the columns need to show the name besides them.
    readonly property real minWidth: _unit * 40
    readonly property var columns: [
        { title: "", width: _unit * 1.5 },
        { title: texts.t("material.col.time"), width: _unit * 8 },
        { title: texts.t("material.col.name"), width: 0 },
        { title: texts.t("material.col.role"), width: _unit * 6 },
        { title: texts.t("material.col.scene"), width: _unit * 3 },
        { title: texts.t("material.col.shot"), width: _unit * 3 },
        { title: texts.t("material.col.take"), width: _unit * 2.5 },
        { title: texts.t("material.col.length"), width: _unit * 3.5 },
        { title: texts.t("material.col.files"), width: _unit * 3 }
    ]

    spacing: 0

    // Narrower than the columns need, the table scrolls sideways.
    Flickable {
        id: sideways
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        contentWidth: Math.max(width, table.minWidth)
        contentHeight: height
        flickableDirection: Flickable.HorizontalFlick
        QQC2.ScrollBar.horizontal: QQC2.ScrollBar {}

        KanteTableHeader {
            id: head
            objectName: "recordingHead"
            width: sideways.contentWidth
            columns: table.columns
        }

        ListView {
            id: list
            objectName: "recordingRows"
            anchors.top: head.bottom
            anchors.bottom: parent.bottom
            width: sideways.contentWidth
            clip: true
            model: table.rows
            QQC2.ScrollBar.vertical: QQC2.ScrollBar {}

            delegate: Item {
                id: line
                required property var modelData
                objectName: "recording." + modelData.id
                readonly property bool selected: modelData.id === table.currentId
                readonly property var cells: [
                    modelData.start,
                    modelData.name,
                    modelData.roleName,
                    modelData.sceneNumber,
                    modelData.shotNumber,
                    modelData.take === null ? "" : String(modelData.take),
                    modelData.length,
                    String(modelData.fileCount)
                ]

                width: ListView.view.width
                height: KanteStyle.heightMedium

                Rectangle {
                    anchors.fill: parent
                    color: line.selected ? KanteStyle.selectionColor : "transparent"
                }
                Rectangle {
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    height: 1
                    color: KanteStyle.ruleColor
                }

                Repeater {
                    model: line.cells

                    QQC2.Label {
                        required property int index
                        required property string modelData
                        x: head.columnX(index + 1)
                        width: head.columnWidth(index + 1)
                        anchors.verticalCenter: parent.verticalCenter
                        elide: Text.ElideRight
                        color: KanteStyle.textColor
                        text: modelData
                    }
                }

                // What needs a look: a file is gone, or Klappe has a suggestion.
                QQC2.Label {
                    objectName: "mark." + line.modelData.id
                    x: head.columnX(0)
                    width: head.columnWidth(0)
                    anchors.verticalCenter: parent.verticalCenter
                    horizontalAlignment: Text.AlignHCenter
                    visible: text !== ""
                    font.bold: true
                    color: line.modelData.missing ? KanteStyle.warningColor : KanteStyle.accentTextColor
                    text: line.modelData.missing ? "!" : (line.modelData.suggestions.length > 0 ? "?" : "")
                    Accessible.name: line.modelData.missing ? table.texts.t("material.fileMissing") : table.texts.t("material.suggestions")
                }

                TapHandler { onTapped: table.picked(line.modelData.id) }
            }
        }
    }

    QQC2.Label {
        objectName: "noRecordings"
        visible: table.rows.length === 0
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.largeSpacing
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: table.texts.t("material.noRecordings")
    }
}
