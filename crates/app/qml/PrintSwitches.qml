pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The on/off choices of the print dialog, one per entry of `PrintChoices.switches`; one that
// does not apply to the scope is hidden. The colour strip, last, says below why it cannot be had.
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
        // Sides print no colour strip.
        return key !== "strip" || choices.scope !== "sides"
    }

    Repeater {
        model: section.choices.switches

        KanteSwitch {
            id: toggle
            required property var modelData

            objectName: modelData.key
            visible: section.applies(modelData.key)
            text: section.texts.t(modelData.label)
            enabled: !section.choices.isBlocked(modelData.key)
            Accessible.description: section.choices.isBlocked(modelData.key) ? section.choices.stripBlocked : ""
            checked: section.choices.isOn(modelData.key)
            onToggled: {
                section.choices.turn(modelData.key, checked)
                checked = Qt.binding(() => section.choices.isOn(toggle.modelData.key))
            }
        }
    }

    QQC2.Label {
        objectName: "stripReason"
        Layout.fillWidth: true
        visible: section.applies("strip") && text !== ""
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: section.choices.stripBlocked
    }
}
