import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-15: the screenplay as it prints. The pages of `scriptPrintJson`, placed as the PDF places
// them (title page, page numbers, scene numbers at both sides), one under the other, scaled to
// the view's width and at most to the size of the paper on the screen. Read only.
//
//  ┌──────────────┐
//  │          2.  │   each text at its place in points; the page drawn in points, then scaled
//                         by `zoom` as a whole, so a line is as wide as on paper
//  │ INT. SAAL    │
//  │      ANNA    │
//  └──────────────┘
KanteListView {
    id: sheetList

    /// What the page is scaled to: the view's width, or so that one page shows whole.
    enum Fit {
        Width,
        Page
    }

    required property var controller
    required property var texts
    property int fit: PrintView.Fit.Width
    /// `{ fontPt, ascentPt, pages: [{ width, height, watermark: null | { x, y, size, angle, text },
    ///    boxes: [{ x, y, width, height, color }],
    ///    texts: [{ x, y, bold, italic, underline, text, shaded }] }] }`.
    property var sheet: ({ fontPt: 0, ascentPt: 0, pages: [] })
    /// Pixels per point: a 96 dpi screen shows the paper at its size; a narrower view less.
    readonly property real fullScale: 96 / 72
    readonly property real pageWidth: sheet.pages.length > 0 ? sheet.pages[0].width : 1
    /// Leaves the bar's room whether it shows or not: a zoom that followed the bar would hide
    /// the bar by shrinking the page, then show it again, without end.
    readonly property real widthZoom: (width - barWidth - 2 * Kirigami.Units.largeSpacing) / pageWidth
    readonly property real pageHeight: sheet.pages.length > 0 ? sheet.pages[0].height : 1
    readonly property real zoom: fit === PrintView.Fit.Width
        ? Math.min(fullScale, widthZoom)
        : Math.min(fullScale, widthZoom, (height - 2 * Kirigami.Units.largeSpacing) / pageHeight)

    /// The index of the title page among the pages, -1 without one: a click on it asks for the form.
    property int titleIndex: -1
    signal titlePageClicked()

    /// Lays the session's text out again.
    function reload() {
        sheet = JSON.parse(controller.scriptPrintJson())
    }

    /// Shows script page `page` (from 1) of `pages` at the top: the title page, if the sheet has
    /// one, comes before the pages the layout counts.
    function goToPage(page, pages) {
        const first = sheet.pages.length - pages
        positionViewAtIndex(Math.max(0, Math.min(first + page - 1, sheet.pages.length - 1)), ListView.Beginning)
    }

    clip: true
    spacing: Kirigami.Units.largeSpacing
    topMargin: Kirigami.Units.largeSpacing
    bottomMargin: Kirigami.Units.largeSpacing
    model: sheet.pages
    Accessible.name: texts.t("screenplay.print")

    delegate: KanteCard {
        id: page
        required property var modelData
        required property int index

        objectName: "page." + index
        // An anchor, not x: the list sets a delegate's x when it makes it. Centred left of the bar.
        anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
        anchors.horizontalCenterOffset: -(sheetList.width - sheetList.rowWidth) / 2
        width: modelData.width * sheetList.zoom
        height: modelData.height * sheetList.zoom
        color: KanteStyle.cardColor
        borderColor: KanteStyle.frameColor
        chamfer: 0

        // The title page opens its form (DB-06).
        TapHandler {
            enabled: page.index === sheetList.titleIndex
            cursorShape: Qt.PointingHandCursor
            onTapped: sheetList.titlePageClicked()
        }
        QQC2.ToolTip.text: texts.t("titlepage.edit")
        QQC2.ToolTip.visible: page.index === sheetList.titleIndex && titleHover.hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        HoverHandler { id: titleHover }

        Item {
            width: page.modelData.width
            height: page.modelData.height
            transform: Scale { xScale: sheetList.zoom; yScale: sheetList.zoom }

            // The recipient's name (K-16), under the lines: it rises from its baseline's start.
            Repeater {
                model: page.modelData.watermark ? [page.modelData.watermark] : []
                delegate: Text {
                    id: mark
                    required property var modelData
                    objectName: "watermark"
                    x: modelData.x
                    y: modelData.y - baselineOffset
                    text: modelData.text
                    textFormat: Text.PlainText
                    font.family: KanteStyle.monoFamily
                    font.pixelSize: Math.max(1, Math.round(modelData.size))
                    font.bold: true
                    color: KanteStyle.frameColor
                    transform: Rotation {
                        origin.y: mark.baselineOffset
                        angle: -mark.modelData.angle
                    }
                }
            }

            // Highlighted speeches (K-15), under the text.
            Repeater {
                model: page.modelData.boxes
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    objectName: "box." + index
                    x: modelData.x
                    y: modelData.y
                    width: modelData.width
                    height: modelData.height
                    color: modelData.color
                }
            }

            Repeater {
                model: page.modelData.texts
                delegate: Text {
                    required property var modelData
                    required property int index
                    objectName: "line." + index
                    x: modelData.x
                    y: modelData.y - sheetList.sheet.ascentPt
                    text: modelData.text
                    textFormat: Text.PlainText
                    font.family: KanteStyle.monoFamily
                    font.pixelSize: sheetList.sheet.fontPt
                    font.bold: modelData.bold
                    font.italic: modelData.italic
                    font.underline: modelData.underline
                    // The fields are light in every theme: dark ink on them.
                    color: modelData.shaded ? KanteStyle.stripInk : KanteStyle.textColor
                }
            }
        }
    }
}
