import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "SelectionData.js" as SelectionData

// An image is selected (LH-18), a section of the selection card (D-46): its opacity in percent,
// and a button that swaps its file. Enter in the field, or the keyboard leaving it with a
// changed text, sets the opacity; a value out of range marks the field and changes
// nothing. The place, width and turn stay when the file is swapped.
ColumnLayout {
    id: card

    required property var texts
    required property var controller

    /// What the bridge says of the selection; the selection card gives it to every section.
    property var described: SelectionData.describe(card.controller)
    readonly property var info: {
        const d = card.described
        return d.kind === "image" ? d : null
    }
    /// The field has the focus: letters and Delete are text, not keys for the selection.
    readonly property bool typing: opacityField.typing

    readonly property real percent: 100

    readonly property bool shown: info !== null
    readonly property string title: card.texts.t("image.card")

    visible: card.shown
    spacing: Kirigami.Units.smallSpacing

    onInfoChanged: card.fill()
    Component.onCompleted: card.fill()

    function fill() {
        if (!info) {
            return
        }
        opacityField.shown = card.texts.num(info.opacity * card.percent, 0)
        if (!opacityField.typing) {
            opacityField.text = opacityField.shown
        }
    }

    function setOpacity() {
        if (opacityField.text === opacityField.shown) {
            opacityField.invalid = false
            return
        }
        const typed = opacityField.text
        const ok = card.controller.setImageOpacity(typed)
        if (ok) {
            card.fill()
            opacityField.text = opacityField.shown
        }
        opacityField.invalid = !ok
    }

    // The file dialog, made on the first click: one that exists takes the keyboard focus of the
    // plan's fields.
    Component {
        id: replaceDialogComponent
        AppFileDialog {
            returnTo: card.Window.window
            title: card.texts.t("image.replacePick")
            nameFilters: [card.texts.t("background.filter")]
            onAccepted: card.controller.replaceImage(selectedFile.toString())
        }
    }
    property var replaceDialog: null
    function askReplace() {
        if (!replaceDialog) {
            replaceDialog = replaceDialogComponent.createObject(card, { objectName: "replaceDialog" })
        }
        replaceDialog.open()
    }

    RowLayout {
        spacing: Kirigami.Units.smallSpacing

        LabeledField {
            id: opacityField
            fieldName: "imageOpacityField"
            label: card.texts.t("field.opacity")
            onAccepted: card.setOpacity()
        }
        KanteButton {
            objectName: "imageReplace"
            Layout.alignment: Qt.AlignBottom
            text: card.texts.t("image.replace")
            onClicked: card.askReplace()
        }
    }
}
