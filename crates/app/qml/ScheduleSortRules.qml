import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// N-03: up to four sort keys one after another. A rule left at "—" counts as none, a key
// chosen twice once.
//
//  Regel 1 [Drehort ▾]   Regel 2 [Spielort ▾]   …
ColumnLayout {
    id: rules

    required property var texts
    /// The keys offered, as `scheduleJson` names them.
    property var keys: []
    /// The keys chosen, in order.
    property var chosen: []

    readonly property int count: 4

    signal picked()

    // Shows `list`.
    function show(list) {
        chosen = list.slice(0, count)
        for (let n = 0; n < boxes.count; n++) {
            boxes.itemAt(n).box.currentIndex = keys.indexOf(list[n]) + 1
        }
    }

    function collect() {
        const found = []
        for (let n = 0; n < boxes.count; n++) {
            const key = keys[boxes.itemAt(n).box.currentIndex - 1]
            if (key && !found.includes(key)) {
                found.push(key)
            }
        }
        chosen = found
        picked()
    }

    spacing: Kirigami.Units.smallSpacing

    Repeater {
        id: boxes
        model: rules.count

        RowLayout {
            required property int index
            property alias box: choice

            spacing: Kirigami.Units.smallSpacing

            Text {
                text: rules.texts.t("schedule.sortRule", { n: index + 1 })
                color: KanteStyle.textColor
                font: KanteStyle.defaultFont
            }
            KanteComboBox {
                id: choice
                objectName: "rule" + index
                Layout.fillWidth: true
                Accessible.name: rules.texts.t("schedule.sortRule", { n: index + 1 })
                model: [rules.texts.t("schedule.sort.none")].concat(rules.keys.map(k => rules.texts.t("schedule.sort." + k)))
                onActivated: rules.collect()
            }
        }
    }
}
