import QtQuick
import org.kde.kirigami as Kirigami
import "ChoiceData.js" as ChoiceData
import "ShotData.js" as ShotData
import "TrackData.js" as TrackData

// The fields of the selected shot (D-71): ShotCard with the file dialog of its picture, in the
// shot panel in place of the list (ShotPanel). Every change is one undo step; a field left
// unchanged edits nothing (ShotCard).
Item {
    id: fields

    required property var texts
    required property var controller
    property var shot: null
    /// Esc in a field: the panel shows its list again.
    signal backRequested()

    // The plan's window shortcuts do not reach the plan from here: Esc always goes back to the list.
    Keys.onShortcutOverride: event => event.accepted = ShotData.keepsPlanKey(event) || event.key === Qt.Key_Escape

    Keys.onEscapePressed: event => {
        backRequested()
        event.accepted = true
    }

    /// The card itself has the keyboard, no input: keys that were meant for the list edit nothing.
    function focusCard() {
        details.forceActiveFocus()
    }

    /// A command of the palette that needs this column's dialog (ShotPanel `ask`): "image".
    function ask(what) {
        if (what === "image" && shot) {
            imageDialog.open()
        }
    }

    // Counts refused values; the card's text bindings read it, so they snap back to the model.
    property int refused: 0

    // The shot's own lens as text; empty if it follows its camera.
    readonly property string ownLens: shot && shot.own_lens_mm !== null ? texts.num(shot.own_lens_mm, 1) : ""

    // The camera's marks state a lens: they give the shot's, a span for a zoom (LH-33).
    readonly property bool lensMarked: !!shot && shot.lens_from_marks
    readonly property string markedLens: shot ? ShotData.lensLabel(texts, shot) : ""

    readonly property var cameras: TrackData.of(controller.tracksJson).filter(t => t.kind === "camera")
    readonly property var figures: TrackData.of(controller.tracksJson).filter(t => t.kind === "figure")

    // The characters the 180° axis runs between: {a, b, own}, or null (LH-40).
    readonly property var axis: ChoiceData.of(controller.choicesJson).axis
    readonly property var sizes: ChoiceData.of(controller.choicesJson).size
    readonly property var angles: ChoiceData.of(controller.choicesJson).angle
    readonly property var movements: ChoiceData.of(controller.choicesJson).movement

    // Sends one field of shot `id`; a refusal resets the fields.
    function send(id, field, value) {
        if (!controller.editShot(id, field, value)) {
            refused++
        }
    }

    AppFileDialog {
        id: imageDialog
        returnTo: fields.Window.window
        objectName: "shotImageDialog"
        title: fields.texts.t("shot.imagePickTitle")
        nameFilters: [fields.texts.t("background.filter")]
        onAccepted: {
            if (fields.shot && !fields.controller.setShotImage(fields.shot.id, selectedFile.toString())) {
                fields.refused++
            }
        }
    }

    ShotCard {
        id: details
        objectName: "shotDetails"
        anchors.fill: parent
        anchors.margins: Kirigami.Units.smallSpacing
        texts: fields.texts
        controller: fields.controller
        shot: fields.shot
        refused: fields.refused
        cameras: fields.cameras
        figures: fields.figures
        axis: fields.axis
        sizes: fields.sizes
        angles: fields.angles
        movements: fields.movements
        ownLens: fields.ownLens
        lensMarked: fields.lensMarked
        markedLens: fields.markedLens
        onSent: (id, field, value) => fields.send(id, field, value)
        onTurnedDown: fields.refused++
        onImageRequested: imageDialog.open()
    }
}
