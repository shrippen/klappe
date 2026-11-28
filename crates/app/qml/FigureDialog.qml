import QtQuick
import QtQuick.Controls as QQC2
import Kante

// "New figure …" of the figure tool: the project dialog's character form (CharacterEditor) in a
// dialog of its own, so a figure is made where it is placed. The form's Add makes it through
// the controller as in File > Project > Figures.
KanteDialog {
    id: dialog

    required property var texts
    required property var controller
    /// The project's characters, so the new one starts with a colour not yet used.
    property var characters: []

    /// The character `id` was made.
    signal made(string id)

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    standardButtons: QQC2.Dialog.Cancel
    rejectText: texts.t("form.cancel")

    onAboutToShow: {
        form.reset()
        form.load()
    }
    onOpened: form.forceActiveFocus()

    CharacterEditor {
        id: form
        objectName: "characterForm"
        width: parent ? parent.width : implicitWidth
        texts: dialog.texts
        controller: dialog.controller
        characters: dialog.characters
        onDone: result => {
            dialog.close()
            dialog.made(String(result))
        }
    }
}
