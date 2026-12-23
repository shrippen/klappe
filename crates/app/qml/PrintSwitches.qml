pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// The on/off choices of the print dialog, one per entry of `PrintChoices.switches`; one that
// does not apply to the scope is hidden.
ColumnLayout {
    id: section

    required property var texts
    required property PrintChoices choices
    /// How many versions are locked: revisions are asked from one.
    property int versions: 0

    spacing: Kirigami.Units.smallSpacing

    // Sides print no revision marks, the changed pages nothing else.
    function applies(key) {
        if (key === "revisions") {
            return versions > 0 && choices.scope !== "sides" && choices.scope !== "changed"
        }
        return true
    }

    Repeater {
        model: section.choices.switches

        KanteSwitch {
            id: toggle
            required property var modelData

            objectName: modelData.key
            visible: section.applies(modelData.key)
            text: section.texts.t(modelData.label)
            checked: section.choices.isOn(modelData.key)
            onToggled: {
                section.choices.turn(modelData.key, checked)
                checked = Qt.binding(() => section.choices.isOn(toggle.modelData.key))
            }
        }
    }
}
