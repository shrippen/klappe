pragma ComponentBehavior: Bound
import QtQuick
import "."

/**
 * The scale of a KanteFalseColor: five patches with their stops, the brightest on top, as beside a
 * monitor. The words are the app's.
 *
 *   labels    five texts from under to over. The default names the ranges of KanteFalseColor's own
 *             `tolerance` and `limit`: an app that sets those sets the labels too
 *   title     what the numbers are, e.g. "Blenden"; always set one
 */
Item {
    id: scale

    property var labels: ["< −1", "−1 … −⅓", "±⅓", "+⅓ … +1", "> +1"]
    property string title: ""

    readonly property font _font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, true)
    readonly property real _widest: {
        let w = 0
        for (const label of labels) {
            w = Math.max(w, metrics.advanceWidth(String(label)))
        }
        return Math.ceil(w) + 2 * KanteStyle.unit(6)
    }

    implicitWidth: Math.max(KanteStyle.unit(72), _widest, heading.visible ? heading.implicitWidth : 0)
    implicitHeight: stack.implicitHeight
    Accessible.role: Accessible.Grouping
    Accessible.name: scale.title

    FontMetrics {
        id: metrics

        font: scale._font
    }

    Column {
        id: stack

        width: parent.width

        KanteSectionLabel {
            id: heading

            visible: scale.title !== ""
            width: parent.width
            bottomPadding: KanteStyle.unit(4)
            text: scale.title
        }
        Repeater {
            model: 5

            Rectangle {
                required property int index
                readonly property int level: 4 - index

                objectName: "kanteFalseColorPatch"
                width: stack.width
                height: text.implicitHeight + 2 * KanteStyle.unit(3)
                color: KanteStyle.falseColor(level)

                Text {
                    id: text

                    anchors.centerIn: parent
                    // Squeezed by the app: smaller before it is cut.
                    width: parent.width - 2 * KanteStyle.unit(4)
                    horizontalAlignment: Text.AlignHCenter
                    fontSizeMode: Text.HorizontalFit
                    minimumPointSize: KanteStyle.smallFont.pointSize * 0.75
                    elide: Text.ElideRight
                    text: scale.labels[parent.level] ?? ""
                    color: KanteStyle.falseColorInk
                    font: scale._font
                }
            }
        }
    }
}
