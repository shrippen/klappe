import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-78: the tables of a report, one under the other with their titles as the PDF has them. The
// cells are the file's, as the session hands them over (`controller.reportTables`); nothing is
// worked out here. A long text wraps in its cell; a table wider than the view scrolls sideways.
//
//  Statistik                          <- title of the table
//  Figur     Szenen   Repliken  …      <- head
//  ANNA      2        3         …
//  BOB       2        2         …
//
//  Spielorte                          <- the next table
ColumnLayout {
    id: block

    required property var texts
    /// `[{ title, head, rows }]`, as `controller.reportTables` has them.
    property var tables: []

    /// Wide enough for the shortest column, narrow enough that two share a screen.
    readonly property real minColumn: Kirigami.Units.gridUnit * 3
    readonly property real maxColumn: Kirigami.Units.gridUnit * 28
    readonly property real gap: KanteStyle.unit(10)
    readonly property real pad: Kirigami.Units.smallSpacing
    readonly property real charWidth: metrics.averageCharacterWidth
    /// The lines of the list: a title, a head or a row each, in order (`flatten`).
    readonly property var lines: flatten(block.tables)
    /// The widest table, which the sideways scroll takes.
    readonly property real tableWidth: lines.reduce((w, l) => Math.max(w, l.width), 0)

    spacing: 0

    FontMetrics {
        id: metrics
        font: KanteStyle.defaultFont
    }

    // The width of a column: its longest text, within the bounds.
    function widthOf(table, index) {
        let longest = String(table.head[index]).length
        for (const row of table.rows) {
            longest = Math.max(longest, String(row[index]).length)
        }
        return Math.min(maxColumn, Math.max(minColumn, longest * charWidth + 2 * pad))
    }

    function flatten(list) {
        const out = []
        for (const table of list) {
            const widths = table.head.map((h, i) => widthOf(table, i))
            const width = widths.reduce((a, b) => a + b, 0) + Math.max(0, widths.length - 1) * gap
            out.push({ kind: "title", text: table.title, width: width })
            out.push({ kind: "head", widths: widths, titles: table.head, width: width })
            for (const row of table.rows) {
                out.push({ kind: "row", widths: widths, cells: row, width: width })
            }
        }
        return out
    }

    Flickable {
        id: sideways
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        contentWidth: Math.max(width, block.tableWidth)
        contentHeight: height
        flickableDirection: Flickable.HorizontalFlick
        QQC2.ScrollBar.horizontal: QQC2.ScrollBar {}

        ListView {
            id: list
            objectName: "reportLines"
            width: sideways.contentWidth
            height: sideways.height
            clip: true
            model: block.lines
            QQC2.ScrollBar.vertical: QQC2.ScrollBar {}

            delegate: Loader {
                id: line
                required property var modelData
                width: ListView.view.width
                sourceComponent: modelData.kind === "title" ? titleLine
                    : (modelData.kind === "head" ? headLine : rowLine)

                Component {
                    id: titleLine
                    KanteSectionLabel {
                        objectName: "reportTitle"
                        topPadding: Kirigami.Units.largeSpacing
                        text: line.modelData.text
                        Accessible.role: Accessible.Heading
                    }
                }

                Component {
                    id: headLine
                    KanteTableHeader {
                        objectName: "reportHead"
                        columns: line.modelData.titles.map((title, i) => ({ title: title, width: line.modelData.widths[i] }))
                    }
                }

                Component {
                    id: rowLine
                    Item {
                        id: row
                        objectName: "reportRow"
                        height: cells.height + 2 * block.pad

                        Row {
                            id: cells
                            y: block.pad
                            spacing: block.gap

                            Repeater {
                                model: line.modelData.cells

                                QQC2.Label {
                                    required property int index
                                    required property string modelData
                                    width: line.modelData.widths[index]
                                    wrapMode: Text.Wrap
                                    color: KanteStyle.textColor
                                    text: modelData
                                }
                            }
                        }
                        Rectangle {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            height: 1
                            color: KanteStyle.ruleColor
                        }
                    }
                }
            }
        }
    }
}
