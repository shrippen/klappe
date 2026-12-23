import QtQuick
import Kante
import "StrandData.js" as StrandData

// K-43: a thin bar in its colour per strand of a scene, the first four. The names are said by
// the row that holds them (StrandData.js).
Row {
    id: bars

    /// `[{ id, name, color }]`.
    property var strands: []

    spacing: KanteStyle.unit(1)
    visible: strands.length > 0

    Repeater {
        model: bars.strands.slice(0, StrandData.MAX_BARS)

        Rectangle {
            required property var modelData
            objectName: "strandBar." + modelData.id
            width: KanteStyle.unit(3)
            height: bars.height
            color: KanteStyle.labelColor(modelData.color)
        }
    }
}
