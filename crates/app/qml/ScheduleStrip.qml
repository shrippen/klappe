import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ScheduleData.js" as ScheduleData
import "StrandData.js" as StrandData

// D-79: one strip of the board. A scene in its stripboard colour (int/ext, day/night), the words
// always on it, its synopsis as a second line; a scene without either word and a free line (N-02)
// on the theme's neutral surface, a banner's words across it. A free line shows its time and
// whether it stays off the print. A scene's stamp stands beside the heading and its strands on a
// line of their own (K-43), both on the theme's opaque ground, so they read on every strip colour.
//
//  ┌ 12  INT  TAG   SÄNGERSAAL                        1 3/8   1, 2, 5 ┐
//  │     ▌Liebe  ▌Erbe                                                │
//  │     Anna findet den Brief.                                       │
//  └──────────────────────────────────────────────────────────────────┘
Rectangle {
    id: strip

    required property var texts
    /// The strip as `scheduleJson` has it (`kind` "scene" or a free line's).
    required property var info
    /// The scene on view.
    property bool current: false

    readonly property bool scene: info.kind === "scene"
    readonly property bool banner: info.kind === "banner"
    readonly property bool coloured: scene && (info.tone || "") !== ""
    readonly property color ink: coloured ? KanteStyle.stripInk : KanteStyle.textColor
    readonly property color dimInk: coloured ? KanteStyle.stripInkDim : KanteStyle.mutedTextColor
    readonly property font figureFont: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, false)
    readonly property string title: banner && info.note ? info.note
        : !scene ? texts.t("schedule." + info.kind)
        : (info.place || info.heading || texts.t("scene.notInBook"))
    readonly property string second: scene ? (info.synopsis || "") : banner ? "" : (info.note || "")
    readonly property var strands: info.strands || []
    readonly property string stamp: info.stamp || ""
    /// Who or where cannot be had on the strip's day (N-51); empty for nothing.
    readonly property string warning: ScheduleData.blockedText(texts, info.blocked)
    /// What a screen reader says of the strip.
    readonly property string description: {
        if (!scene) {
            const time = info.duration ? texts.t("schedule.durationOf", { time: info.duration }) : ""
            const hidden = info.no_print ? texts.t("schedule.noPrintMark") : ""
            return [title, second, time, hidden].filter(s => s !== "").join(", ")
        }
        const parts = [info.number, info.setting, info.time, title]
        if (info.length) {
            parts.push(texts.t("scenelist.length", { length: info.length }))
        }
        if (info.cast.length > 0) {
            parts.push(texts.t("schedule.cast", { numbers: info.cast.join(", ") }))
        }
        if (info.not_in_book) {
            parts.push(texts.t("schedule.cut"))
        }
        parts.push(StrandData.listed(texts, strands), StrandData.stamped(texts, stamp), second, warning)
        return parts.filter(s => s !== "").join(", ")
    }

    implicitHeight: lines.implicitHeight + Kirigami.Units.smallSpacing * 2
    color: coloured ? KanteStyle.stripColor(info.tone) : KanteStyle.cardColor
    // The white strip hardly stands out on the light ground: every strip has a line around it.
    // Red, with a sign and word below, when something is blocked (N-51).
    border.width: warning !== "" ? 2 : 1
    border.color: warning !== "" ? KanteStyle.negativeTextColor : KanteStyle.frameColor

    KanteHoverTip {
        objectName: "blockedTip"
        // The strands only when their line cannot name them all.
        text: [strip.warning, strandNames.complete ? "" : StrandData.tip(strip.texts, strip.strands, strip.stamp)]
            .filter(s => s !== "").join(" · ")
    }

    // The scene on view, marked by a bar, not by the colour of the strip.
    Rectangle {
        objectName: "currentMark"
        visible: strip.current
        width: Kirigami.Units.smallSpacing
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        color: KanteStyle.focusColor
    }

    ColumnLayout {
        id: lines
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        anchors.leftMargin: Kirigami.Units.largeSpacing
        anchors.rightMargin: Kirigami.Units.largeSpacing
        spacing: 0

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            Text {
                objectName: "number"
                color: strip.ink
                textFormat: Text.PlainText
                font: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, true)
                visible: strip.scene
                Layout.minimumWidth: Kirigami.Units.gridUnit * 1.5
                text: strip.info.number || ""
            }
            Text {
                objectName: "setting"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: text !== ""
                text: strip.info.setting || ""
            }
            Text {
                objectName: "time"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: text !== ""
                text: strip.info.time || ""
            }
            Text {
                objectName: "title"
                Layout.fillWidth: true
                // The place gives way first: the figures stay readable.
                Layout.minimumWidth: Kirigami.Units.gridUnit * 3
                text: strip.title
                textFormat: Text.PlainText
                elide: Text.ElideRight
                horizontalAlignment: strip.banner ? Text.AlignHCenter : Text.AlignLeft
                color: strip.ink
                font.bold: strip.banner
                font.family: KanteStyle.defaultFont.family
                font.pointSize: KanteStyle.defaultFont.pointSize
                font.strikeout: strip.info.not_in_book === true
            }
            Rectangle {
                visible: strip.stamp !== ""
                implicitWidth: stampChip.width
                implicitHeight: stampChip.implicitHeight
                color: KanteStyle.backgroundColor

                KanteChip {
                    id: stampChip
                    objectName: "stamp"
                    width: Math.min(implicitWidth, Kirigami.Units.gridUnit * 6)
                    interactive: false
                    chipColor: KanteStyle.textColor
                    text: strip.stamp
                }
            }
            Text {
                objectName: "noPrint"
                color: strip.dimInk
                font: KanteStyle.smallFont
                textFormat: Text.PlainText
                visible: strip.info.no_print === true
                text: strip.texts.t("schedule.noPrintMark")
            }
            Text {
                objectName: "duration"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: text !== ""
                text: strip.info.duration || ""
            }
            Text {
                objectName: "cut"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: strip.info.not_in_book === true
                text: strip.texts.t("schedule.cut")
            }
            // On the opaque ground: the pill reads on every strip colour.
            Rectangle {
                objectName: "blocked"
                visible: strip.warning !== ""
                implicitWidth: pill.implicitWidth
                implicitHeight: pill.implicitHeight
                color: KanteStyle.backgroundColor

                KantePill {
                    id: pill
                    status: KantePill.State.Failed
                    text: strip.texts.t("schedule.blocked")
                }
            }
            Text {
                objectName: "length"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: text !== ""
                text: strip.info.length || ""
            }
            Text {
                objectName: "cast"
                color: strip.ink
                font: strip.figureFont
                textFormat: Text.PlainText
                visible: text !== ""
                Layout.maximumWidth: strip.width / 4
                elide: Text.ElideRight
                text: (strip.info.cast || []).join(", ")
            }
        }
        // As wide as its names, on the opaque ground.
        Item {
            visible: strip.strands.length > 0
            Layout.fillWidth: true
            implicitHeight: strandNames.implicitHeight + KanteStyle.unit(4)

            Rectangle {
                objectName: "strandGround"
                width: strandNames.implicitWidth + KanteStyle.unit(8)
                height: parent.height
                color: KanteStyle.backgroundColor
            }
            StrandLine {
                id: strandNames
                x: KanteStyle.unit(4)
                y: KanteStyle.unit(2)
                width: parent.width - KanteStyle.unit(8)
                height: implicitHeight
                strands: strip.strands
            }
        }
        Text {
            objectName: "second"
            visible: text !== ""
            Layout.fillWidth: true
            text: strip.second
            textFormat: Text.PlainText
            elide: Text.ElideRight
            color: strip.dimInk
            font: KanteStyle.smallFont
        }
    }
}
