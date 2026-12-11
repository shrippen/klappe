pragma ComponentBehavior: Bound
import QtQuick
import "."

/**
 * Waveform of a picture (for Klappe Companion's greenscreen meter), as on a camera monitor: per
 * column of the picture how dark, how bright and how bright in the middle it is, over a target
 * band. It shows at a glance where along the wall light is missing.
 *
 *      +1 ┤          ▒▒▒
 *    +0,5 ┤▁▁▁▁▁▁▁▁▁▒▒━━▒▒▁▁▁  bandTo
 *       0 ┤▒▒━━━━━━━━▒▒  ▒━━▒
 *    −0,5 ┤━━▒▒▔▔▔▔▔▔▔▔▔▔▔▔▔━━  bandFrom
 *      −1 ┤▒▒
 *          left … right of the picture
 *
 *   model           per column {low, mid, high}, or null (nothing measured there)
 *   minValue, maxValue   ends of the axis (default −2 and 2); what lies outside shows at the edge
 *   bandFrom, bandTo     the target band; the same value twice: none
 *   ticks           values with a line and a label; one outside the axis is left out
 *   formatter       function (value) -> string for the labels
 *   yTitle, xTitle  what the axes are, always set both
 *
 * It lies on the dark stage in every theme, like the picture it belongs to.
 */
Rectangle {
    id: wave

    property var model: []
    property real minValue: -2
    property real maxValue: 2
    property real bandFrom: 0
    property real bandTo: 0
    property var ticks: [-1, 0, 1]
    property var formatter: value => (value > 0 ? "+" : value < 0 ? "−" : "") + Math.abs(value)
    property string yTitle: ""
    property string xTitle: ""

    readonly property font _font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)

    readonly property var _columns: model ?? []
    readonly property var _ticks: (ticks ?? []).filter(t => t >= minValue && t <= maxValue)

    /** Height of a value in the plot, from its top; cut to the plot. */
    function yOf(value) {
        const part = (wave.maxValue - value) / (wave.maxValue - wave.minValue)
        return Math.max(0, Math.min(1, part)) * plot.height
    }

    implicitWidth: KanteStyle.unit(360)
    implicitHeight: KanteStyle.unit(200)
    color: KanteStyle.stageColor
    Accessible.role: Accessible.Chart
    Accessible.name: [wave.yTitle, wave.xTitle].filter(t => t !== "").join(", ")

    TextMetrics {
        id: widest

        font: wave._font
        text: wave._ticks.map(t => wave.formatter(t)).reduce((a, b) => b.length > a.length ? b : a, "")
    }
    Text {
        id: yName

        x: KanteStyle.unit(8)
        y: KanteStyle.unit(6)
        visible: text !== ""
        text: wave.yTitle
        color: KanteStyle.stageTextColor
        font: wave._font
    }
    Text {
        id: xName

        anchors.horizontalCenter: plot.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: KanteStyle.unit(6)
        visible: text !== ""
        text: wave.xTitle
        color: KanteStyle.stageTextColor
        font: wave._font
    }

    Item {
        id: plot

        objectName: "kanteWaveformPlot"
        anchors.fill: parent
        anchors.leftMargin: KanteStyle.unit(16) + widest.advanceWidth
        anchors.rightMargin: KanteStyle.unit(8)
        anchors.topMargin: yName.visible ? yName.height + KanteStyle.unit(14) : KanteStyle.unit(10)
        anchors.bottomMargin: xName.visible ? xName.height + KanteStyle.unit(14) : KanteStyle.unit(10)

        Rectangle {
            objectName: "kanteWaveformBand"
            visible: wave.bandFrom !== wave.bandTo
            width: parent.width
            y: wave.yOf(Math.max(wave.bandFrom, wave.bandTo))
            height: wave.yOf(Math.min(wave.bandFrom, wave.bandTo)) - y
            color: Qt.alpha(KantePalette.dark.positive, 0.25)
        }
        Repeater {
            model: wave._ticks

            Item {
                required property real modelData

                y: wave.yOf(modelData)
                width: plot.width

                Rectangle {
                    width: parent.width
                    height: KanteStyle.borderWidth
                    color: KanteStyle.stageTextColor
                    opacity: 0.3
                }
                Text {
                    anchors.right: parent.left
                    anchors.rightMargin: KanteStyle.unit(6)
                    anchors.verticalCenter: parent.top
                    text: wave.formatter(parent.modelData)
                    color: KanteStyle.stageTextColor
                    font: wave._font
                }
            }
        }
        Repeater {
            model: wave._columns.length

            Item {
                id: column

                required property int index
                readonly property var entry: wave._columns[index] ?? null

                objectName: "kanteWaveformColumn"
                visible: entry !== null
                x: Math.round(index * plot.width / wave._columns.length)
                width: Math.round((index + 1) * plot.width / wave._columns.length) - x
                height: plot.height

                Rectangle {
                    width: parent.width
                    y: column.entry ? Math.min(wave.yOf(column.entry.high), plot.height - KanteStyle.lineWidth) : 0
                    height: column.entry ? Math.max(KanteStyle.lineWidth, wave.yOf(column.entry.low) - y) : 0
                    color: KanteStyle.stageTextColor
                    opacity: 0.35
                }
                Rectangle {
                    width: parent.width
                    y: column.entry ? Math.max(0, Math.min(plot.height - height, wave.yOf(column.entry.mid) - height / 2)) : 0
                    height: KanteStyle.lineWidth
                    color: KanteStyle.stageTextColor
                }
            }
        }
    }
}
