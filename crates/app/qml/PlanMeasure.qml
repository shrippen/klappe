import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// The input card of a typed measure, over the plan and over the selection's card. PlanArea decides
// when it opens; this page holds the field and what Enter and Escape do in it.
Item {
    id: inputs

    required property var texts
    required property var controller
    /// The space under the card. The page itself is the plan's free area (PlanArea `freeArea`):
    /// the card centres in it.
    required property real lift
    /// What the measure field applies: empty while closed (PlanArea `asksMeasure`).
    required property string asksMeasure
    /// The field has the keyboard.
    readonly property bool typing: measureField.activeFocus
    /// The height of the card when it is open, else 0 (the hint stands above it).
    readonly property real cardsHeight: measureCard.visible ? measureCard.height : 0
    readonly property bool measureFocused: measureField.activeFocus

    /// The field gave up the keyboard, or Escape closes it.
    signal measureCloseRequested()

    PlanCard {
        id: measureCard
        objectName: "measureCard"
        visible: inputs.asksMeasure !== ""
        free: inputs
        lift: inputs.lift

        KanteSectionLabel { text: inputs.asksMeasure === "" ? "" : inputs.texts.t("measure." + inputs.asksMeasure) }
        KanteTextField {
            id: measureField
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 4
            objectName: "measureField"
            Accessible.name: inputs.texts.t("measure." + (inputs.asksMeasure || "height"))
            inputMethodHints: Qt.ImhFormattedNumbersOnly
            onTextChanged: invalid = false
            onAccepted: inputs.applyMeasure()
            onActiveFocusChanged: {
                if (!activeFocus) {
                    inputs.measureCloseRequested()
                }
            }
            Keys.onEscapePressed: inputs.measureCloseRequested()
        }
    }

    function openMeasureField() {
        measureField.text = ""
        measureField.forceActiveFocus()
    }

    function clearMeasureField() {
        measureField.text = ""
    }

    function applyMeasure() {
        if (!controller.typeMeasure(measureField.text)) {
            measureField.invalid = true
            return
        }
        measureCloseRequested()
    }
}
