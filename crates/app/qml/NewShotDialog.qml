import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The new shot's short name and description (LH-110). The shot is made on OK or Enter, with
// both as one undo step; Esc and Cancel make none (Q3-07). `ask()` opens it unless the shot
// would be refused anyway (the camera layer is locked, the plan has no camera); a refusal after
// OK reopens it with what was typed.
KanteDialog {
    id: dialog
    objectName: "newShotDialog"

    required property var texts
    required property var controller
    /// A refusal after OK: the caller counts it (the fields of the shot snap back).
    signal refused()
    /// The shot was made; the controller has selected it.
    signal made()

    property bool keepText: false

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    title: texts.t("shot.new")

    function ask() {
        if (controller.canAddShot()) {
            open()
        }
    }

    onAboutToShow: {
        if (!keepText) {
            newShortName.text = ""
            newDescription.text = ""
        }
        keepText = false
    }
    onOpened: newShortName.forceActiveFocus()
    onAccepted: {
        // One call: the shot and its names are one undo step.
        if (controller.addShotNamed(newShortName.text, newDescription.text)) {
            made()
            return
        }
        refused()
        keepText = true
        Qt.callLater(open)
    }

    ColumnLayout {
        width: parent ? parent.width : implicitWidth
        spacing: Kirigami.Units.smallSpacing

        KanteSectionLabel { text: dialog.texts.t("field.shortName") }
        KanteTextField {
            id: newShortName
            objectName: "newShortName"
            Layout.fillWidth: true
            onAccepted: dialog.accept()
        }
        KanteSectionLabel { text: dialog.texts.t("field.description") }
        KanteTextField {
            id: newDescription
            objectName: "newDescription"
            Layout.fillWidth: true
            onAccepted: dialog.accept()
        }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: KanteStyle.mutedTextColor
            text: dialog.texts.t("shot.newHint")
        }
    }
}
