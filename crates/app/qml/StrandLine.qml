import QtQuick
import org.kde.kirigami as Kirigami
import Kante

// K-43, D-31: the strands of a scene on a line of their own, each a bar in its colour with its
// name, never the colour alone. What the width cannot hold is counted.
//
//  ┌ ▌Liebe  ▌Erbe  +2 ┐
//
// From `leastWidth` on, the first strand shows four grid units of its name.
Item {
    id: line

    /// `[{ id, name, color }]`.
    property var strands: []
    property color ink: KanteStyle.textColor

    /// Every name is shown in full.
    readonly property bool complete: fit.count === strands.length && fit.cut === 0
    /// Room for the first strand's bar and name (four grid units at most) and the "+n".
    readonly property real leastWidth: strands.length === 0 ? 0
        : Math.min(itemWidth(strands[0]), barWidth + barGap + Kirigami.Units.gridUnit * 4) + moreWidth(strands.length - 1)
    /// The strands shown, and the width of a name that had to be cut (0 for none).
    readonly property var fit: fitted(width)

    readonly property real barWidth: KanteStyle.unit(3)
    readonly property real barGap: KanteStyle.unit(4)
    readonly property real itemGap: KanteStyle.unit(8)

    // A number of its own: the names are made anew only when it changes, not with every width.
    readonly property int shown: fit.count

    implicitHeight: metrics.height
    implicitWidth: row.implicitWidth

    FontMetrics {
        id: metrics
        font: KanteStyle.smallFont
    }

    function itemWidth(strand) {
        // A pixel more: a Text can be wider than its advance.
        return barWidth + barGap + Math.ceil(metrics.advanceWidth(strand.name)) + 1
    }

    function moreWidth(count) {
        return count > 0 ? itemGap + Math.ceil(metrics.advanceWidth("+" + count)) + 1 : 0
    }

    // All strands if they fit, else as many as leave room for "+n"; at least one, its name cut.
    function fitted(room) {
        if (room <= 0) {
            return { count: 0, cut: 0 }
        }

        const widths = strands.map(s => itemWidth(s))
        const whole = widths.reduce((sum, w) => sum + w, 0) + itemGap * Math.max(0, widths.length - 1)
        if (whole <= room) {
            return { count: widths.length, cut: 0 }
        }

        let used = 0
        let count = 0
        while (count < widths.length) {
            const next = used + (count > 0 ? itemGap : 0) + widths[count]
            if (next + moreWidth(widths.length - count - 1) > room) {
                break
            }
            used = next
            count++
        }
        if (count > 0 || widths.length === 0) {
            return { count: count, cut: 0 }
        }

        const name = room - barWidth - barGap - moreWidth(widths.length - 1)
        return { count: 1, cut: Math.max(1, name) }
    }

    Row {
        id: row
        spacing: line.itemGap

        Repeater {
            model: line.shown

            // The bar lies in the name's left padding: one item less per strand.
            Text {
                required property int index
                readonly property var strand: line.strands[index] ?? ({ id: "", name: "", color: "" })
                readonly property real indent: line.barWidth + line.barGap

                objectName: "strandName." + strand.id
                width: line.fit.cut > 0 ? line.fit.cut + indent : undefined
                leftPadding: indent
                text: strand.name
                textFormat: Text.PlainText
                elide: Text.ElideRight
                color: line.ink
                font: KanteStyle.smallFont

                Rectangle {
                    objectName: "strandBar." + parent.strand.id
                    width: line.barWidth
                    height: line.height
                    color: KanteStyle.labelColor(parent.strand.color)
                }
            }
        }
        Text {
            objectName: "strandMore"
            visible: line.shown > 0 && line.shown < line.strands.length
            text: "+" + (line.strands.length - line.shown)
            color: line.ink
            font: KanteStyle.smallFont
        }
    }
}
