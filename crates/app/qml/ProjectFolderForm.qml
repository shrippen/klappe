import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The project's name and place in the project dialog (D-67): the title, which names the folder
// too, and the folder with its three actions. A rename or a move writes to the disk, so it is no
// undo step; the controller saves first and goes on in the new folder.
//
//   Projekt
//   Titel des Films  [ Wartburg          ] [ Umbenennen ]
//   Der Ordner heißt danach „<Titel>.klappe“.
//   Ordner           ~/Filme/Wartburg.klappe
//   [ Im Dateimanager zeigen ] [ Pfad kopieren ] [ Verschieben … ]
//   ▌ Entwurf im Programmordner. Verschiebe ihn an einen Ort, den du sicherst.
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// The title as the project has it.
    property string title: ""
    /// `Overview.folder`: `{ path, short, url, draft, matches }`; empty without a project.
    property var folder: ({ path: "", short: "", url: "", draft: false, matches: true })

    /// Why the last rename or move was refused; empty after one that went through.
    property string refused: ""

    // A refusal's text is the status line's; the reason belongs beside the form.
    function settle(done) {
        refused = done ? "" : controller.status
        if (!done) {
            controller.clearStatus()
        }
        return done
    }

    function rename() {
        if (!renameButton.enabled) {
            return
        }
        settle(controller.renameFolder(titleField.text))
    }

    function moveTo(parentUrl) {
        settle(controller.moveFolder(parentUrl))
    }

    function copyPath() {
        clipboard.text = folder.path
        clipboard.selectAll()
        clipboard.copy()
    }

    function reveal() {
        Qt.openUrlExternally(folder.url)
    }

    // What was typed and not applied is dropped when the form shows again.
    onVisibleChanged: {
        if (visible) {
            titleField.text = form.title
        }
    }
    onTitleChanged: titleField.text = form.title

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("project.title") }

    KanteSectionLabel { text: form.texts.t("project.titleField") }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteTextField {
            id: titleField
            objectName: "projectTitle"
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            text: form.title
            Accessible.name: form.texts.t("project.titleField")
            onAccepted: form.rename()
            onTextEdited: form.refused = ""
        }
        KanteButton {
            id: renameButton
            objectName: "projectRename"
            text: form.texts.t("project.rename")
            // Also for the title it has, when the folder's name does not fit it yet.
            enabled: titleField.text.trim() !== "" && (titleField.text.trim() !== form.title || !form.folder.matches)
            onClicked: form.rename()
        }
    }
    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: form.texts.t("project.renameHint")
    }

    KanteSectionLabel { text: form.texts.t("project.folder") }
    QQC2.Label {
        objectName: "projectPath"
        Layout.fillWidth: true
        elide: Text.ElideMiddle
        text: form.folder.short
        Accessible.name: form.folder.path
        QQC2.ToolTip.visible: hover.hovered && truncated
        QQC2.ToolTip.text: form.folder.path
        HoverHandler { id: hover }
    }
    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteButton {
            objectName: "projectReveal"
            text: form.texts.t("project.folderReveal")
            onClicked: form.reveal()
        }
        KanteButton {
            objectName: "projectCopy"
            text: form.texts.t("project.folderCopy")
            onClicked: form.copyPath()
        }
        KanteButton {
            objectName: "projectMove"
            text: form.texts.t("project.folderMove")
            onClicked: mover.open()
        }
    }

    KanteCallout {
        objectName: "projectDraft"
        Layout.fillWidth: true
        visible: form.folder.draft
        kind: KanteCallout.Kind.Warn
        text: form.texts.t("project.draftHint")
    }
    KanteCallout {
        objectName: "projectFolderError"
        Layout.fillWidth: true
        visible: form.refused !== ""
        kind: KanteCallout.Kind.Danger
        text: form.refused
    }

    // The clipboard has no QML object; a hidden field copies.
    TextInput {
        id: clipboard
        objectName: "projectClipboard"
        visible: false
    }

    AppFolderDialog {
        id: mover
        objectName: "moveDialog"
        parentWindow: form.Window.window
        title: form.texts.t("project.folderPickMove")
        onAccepted: form.moveTo(selectedFolder.toString())
    }
}
