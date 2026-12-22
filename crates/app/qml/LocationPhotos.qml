pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante

// K-61: the photos of a location: added with the file dialog or by dropping files, ordered with
// the arrows, deleted (Undo brings them back), shown large by a click.
//
//  ┌ Fotos ─────────────────────────┐
//  │ [ 1 ]  [ 2 ]  [ 3 ]            │
//  │ ‹ › ×  ‹ › ×  ‹ › ×            │
//  │ [ Hinzufügen … ]               │
//  └────────────────────────────────┘
ColumnLayout {
    id: section

    required property var texts
    required property var controller
    property var location: null
    /// The project folder as a `file://` URL.
    property string folderUrl: ""

    readonly property var photos: location ? location.photos || [] : []
    readonly property real thumbSize: Kirigami.Units.gridUnit * 9

    function url(file) {
        return folderUrl + "/" + file
    }

    function add(urls) {
        controller.clearStatus()
        controller.addLocationPhotos(location.id, JSON.stringify(Array.from(urls, u => u.toString())))
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("locations.photos") }

    Flow {
        objectName: "photos"
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: section.photos
            delegate: ColumnLayout {
                id: tile

                required property string modelData
                required property int index

                objectName: "photo." + index

                PhotoThumb {
                    objectName: "show"
                    size: section.thumbSize
                    source: section.url(tile.modelData)
                    gone: section.texts.t("locations.photoGone")
                    Accessible.name: section.texts.t("locations.photo", { number: tile.index + 1 })
                    onClicked: viewer.show(tile.index)
                }
                RowLayout {
                    KanteToolButton {
                        objectName: "earlier"
                        enabled: tile.index > 0
                        icon.name: "go-previous"
                        text: section.texts.t("locations.photoEarlier")
                        display: QQC2.AbstractButton.IconOnly
                        onClicked: section.controller.moveLocationPhoto(section.location.id, tile.modelData, tile.index - 1)
                    }
                    KanteToolButton {
                        objectName: "later"
                        enabled: tile.index < section.photos.length - 1
                        icon.name: "go-next"
                        text: section.texts.t("locations.photoLater")
                        display: QQC2.AbstractButton.IconOnly
                        onClicked: section.controller.moveLocationPhoto(section.location.id, tile.modelData, tile.index + 1)
                    }
                    KanteToolButton {
                        objectName: "delete"
                        icon.name: "edit-delete"
                        text: section.texts.t("locations.photoDelete")
                        display: QQC2.AbstractButton.IconOnly
                        onClicked: section.controller.removeLocationPhoto(section.location.id, tile.modelData)
                    }
                }
            }
        }
    }

    KanteButton {
        objectName: "addPhotos"
        text: section.texts.t("locations.addPhotos")
        onClicked: picker.open()
    }
    // Where files are dropped.
    PhotoDrop {
        Layout.fillWidth: true
        Layout.preferredHeight: Kirigami.Units.gridUnit * 3
        hint: section.texts.t("locations.photoDrop")
        onDropped: drop => section.add(drop.urls)
    }

    AppFileDialog {
        id: picker
        objectName: "picker"
        returnTo: section.Window.window
        title: section.texts.t("locations.addPhotos")
        fileMode: FileDialog.OpenFiles
        nameFilters: [section.texts.t("locations.photoFilter")]
        onAccepted: section.add(selectedFiles)
    }

    PhotoViewer {
        id: viewer
        objectName: "viewer"
        texts: section.texts
        urls: section.photos.map(f => section.url(f))
    }
}
