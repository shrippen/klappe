import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// One of the project's word lists (K-24): the words as chips with a cross, and a field that
// adds one; a time of day also says whether it counts as day or night on the stripboard. A
// refusal (empty, already there) shows here.
ColumnLayout {
    id: field

    required property var texts
    required property var controller
    /// The key of `[words]`.
    required property string list
    /// `[{ word, light }]`, `light` for a time of day only.
    required property var entries

    readonly property bool timed: list === "times"
    readonly property var lights: ["day", "night"]

    property string refused: ""

    function add() {
        if (input.text.trim() === "") {
            return
        }
        if (controller.addWord(list, input.text, timed ? String(light.currentValue) : "")) {
            input.text = ""
            refused = ""
            return
        }
        refused = controller.status
        controller.clearStatus()
    }

    function chipText(entry) {
        return timed ? entry.word + " · " + texts.t("words." + entry.light) : entry.word
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: field.texts.t("words." + field.list) }
    Flow {
        objectName: "chips"
        Layout.fillWidth: true
        visible: field.entries.length > 0
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: field.entries
            delegate: KanteChip {
                required property var modelData
                objectName: "word"
                text: field.chipText(modelData)
                removable: true
                removeText: field.texts.t("words.remove", { name: "%1" })
                onRemoveRequested: field.controller.removeWord(field.list, modelData.word)
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteTextField {
            id: input
            objectName: "input"
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            placeholderText: field.texts.t("words.add")
            Accessible.name: field.texts.t("words." + field.list)
            onAccepted: field.add()
            onTextEdited: field.refused = ""
        }
        KanteComboBox {
            id: light
            objectName: "light"
            visible: field.timed
            Accessible.name: field.texts.t("words.light")
            textRole: "text"
            valueRole: "value"
            model: field.lights.map(l => ({ value: l, text: field.texts.t("words." + l) }))
        }
    }
    KanteCallout {
        objectName: "error"
        Layout.fillWidth: true
        visible: field.refused !== ""
        kind: KanteCallout.Kind.Danger
        text: field.refused
    }
}
