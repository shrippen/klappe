pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante

// K-60: the one photo of a role: added or replaced with the file dialog or by dropping a file
// on it (the first of several), removed (Undo brings it back), shown large by a click.
//
//  ┌ Foto ──────────┐
//  │ [            ] │
//  │ [Ersetzen…] ×  │
//  └────────────────┘
ColumnLayout {
    id: section

    required property var texts
    required property var controller
    /// The role, `{ id, profile }`.
    property var role: null
    /// The project folder as a `file://` URL.
    property string folderUrl: ""

    readonly property string roleId: role ? role.id : ""
    readonly property string file: role && role.profile ? role.profile.photo || "" : ""
    readonly property string url: file === "" ? "" : folderUrl + "/" + file
    readonly property string chooseText: texts.t(file === "" ? "role.photoAdd" : "role.photoReplace")
    readonly property real thumbSize: Kirigami.Units.gridUnit * 9

    // The large view is of the role before.
    onRoleIdChanged: viewer.close()

    function set(id, urls) {
        if (id === "" || urls.length === 0) {
            return
        }
        controller.clearStatus()
        controller.setRolePhoto(id, urls[0].toString())
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("role.photo") }

    Item {
        Layout.preferredWidth: section.thumbSize
        Layout.preferredHeight: section.thumbSize

        PhotoThumb {
            objectName: "show"
            anchors.fill: parent
            visible: section.file !== ""
            size: section.thumbSize
            source: section.url
            gone: section.texts.t("locations.photoGone")
            Accessible.name: section.texts.t("role.photo")
            onClicked: viewer.show(0)
        }
        // Over the photo, so a drop replaces it; it takes no clicks.
        PhotoDrop {
            objectName: "drop"
            anchors.fill: parent
            hint: section.file === "" ? section.texts.t("locations.photoDrop") : ""
            onDropped: drop => section.set(section.roleId, drop.urls)
        }
    }

    RowLayout {
        KanteButton {
            objectName: "choose"
            text: section.chooseText
            onClicked: {
                // The file is for the role shown now, also when another is shown on accept.
                picker.roleId = section.roleId
                picker.open()
            }
        }
        KanteToolButton {
            objectName: "delete"
            visible: section.file !== ""
            icon.name: "edit-delete"
            text: section.texts.t("locations.photoDelete")
            display: QQC2.AbstractButton.IconOnly
            onClicked: section.controller.removeRolePhoto(section.roleId)
        }
    }

    AppFileDialog {
        id: picker
        objectName: "picker"
        returnTo: section.Window.window

        property string roleId: ""

        title: section.chooseText
        fileMode: FileDialog.OpenFile
        nameFilters: [section.texts.t("locations.photoFilter")]
        onAccepted: section.set(roleId, [selectedFile])
    }

    PhotoViewer {
        id: viewer
        objectName: "viewer"
        texts: section.texts
        urls: section.url === "" ? [] : [section.url]
    }
}
