import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// The input cards of the plan's tools, over the plan: the length of the scale and the text of a
// note. PlanArea decides when each opens; this page holds the fields and what Enter and Escape do
// in them. The typed measure is PlanMeasure: it stands above the selection's card, these below.
Item {
    id: inputs

    required property var texts
    required property var controller
    /// The space under the cards. The page itself is the plan's free area (PlanArea `freeArea`):
    /// the cards centre in it.
    required property real lift
    /// Scale tool, two points picked (PlanArea `asksLength`).
    required property bool asksLength
    /// A field has the keyboard.
    readonly property bool typing: lengthField.activeFocus || noteField.activeFocus
    /// The height of the card that is open, 0 for none (the hint stands above it).
    readonly property real cardsHeight: Math.max(lengthCard.visible ? lengthCard.height : 0, noteCard.visible ? noteCard.height : 0)

    // Scale tool, two points picked: the length between them. Enter sets the scale, Escape
    // drops the points (it drops them while the field has the focus, too).
    PlanCard {
        id: lengthCard
        objectName: "lengthCard"
        visible: inputs.asksLength
        free: inputs
        lift: inputs.lift

        KanteSectionLabel { text: inputs.texts.t("scale.distance") }
        KanteTextField {
            id: lengthField
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 4
            objectName: "lengthField"
            Accessible.name: inputs.texts.t("scale.distance")
            inputMethodHints: Qt.ImhFormattedNumbersOnly
            onTextChanged: invalid = false
            onAccepted: inputs.setScale()
            Keys.onEscapePressed: inputs.controller.cancelScale()
        }
        KanteButton {
            text: inputs.texts.t("scale.apply")
            onClicked: inputs.setScale()
        }
    }

    // Note tool, or F2 on a selected note: the text of the note. Enter sets it, Escape drops
    // the question; a blank text is refused.
    PlanCard {
        id: noteCard
        objectName: "noteCard"
        visible: inputs.controller.asksNote
        free: inputs
        lift: inputs.lift

        KanteSectionLabel { text: inputs.texts.t("note.text") }
        KanteTextField {
            id: noteField
            objectName: "noteField"
            Layout.preferredWidth: Kirigami.Units.gridUnit * 18
            Layout.fillWidth: true
            Layout.minimumWidth: Kirigami.Units.gridUnit * 4
            Accessible.name: inputs.texts.t("note.text")
            onTextChanged: invalid = false
            onAccepted: inputs.setNote()
            Keys.onEscapePressed: inputs.controller.cancelNote()
        }
        KanteButton {
            objectName: "noteApply"
            text: inputs.texts.t("note.apply")
            onClicked: inputs.setNote()
        }
    }

    Connections {
        target: inputs.controller
        function onAsksNoteChanged() {
            if (!inputs.controller.asksNote) {
                return
            }
            noteField.text = inputs.controller.noteText
            noteField.forceActiveFocus()
            noteField.selectAll()
        }
    }

    function setNote() {
        if (!controller.commitNote(noteField.text)) {
            noteField.invalid = true
        }
    }

    onAsksLengthChanged: {
        lengthField.text = ""
        if (asksLength) {
            lengthField.forceActiveFocus()
        }
    }

    function setScale() {
        if (!controller.calibrate(lengthField.text)) {
            lengthField.invalid = true
        }
    }
}
