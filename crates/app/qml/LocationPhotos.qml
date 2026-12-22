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

                QQC2.AbstractButton {
                    id: show
                    objectName: "show"
                    implicitWidth: section.thumbSize
                    implicitHeight: section.thumbSize
                    Accessible.name: section.texts.t("locations.photo", { number: tile.index + 1 })
                    onClicked: viewer.show(tile.index)

                    contentItem: Image {
                        id: thumb
                        source: section.url(tile.modelData)
                        sourceSize.width: section.thumbSize * 2
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                    }
                    background: Rectangle {
                        color: KanteStyle.backgroundColor
                        border.width: show.visualFocus ? 2 : 1
                        border.color: show.visualFocus ? KanteStyle.focusColor : KanteStyle.mutedTextColor
                    }

                    // A file that is gone or damaged says so.
                    QQC2.Label {
                        anchors.fill: parent
                        visible: thumb.status === Image.Error
                        wrapMode: Text.Wrap
                        horizontalAlignment: Text.AlignHCenter
                        verticalAlignment: Text.AlignVCenter
                        text: section.texts.t("locations.photoGone")
                    }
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
    DropArea {
        Layout.fillWidth: true
        Layout.preferredHeight: Kirigami.Units.gridUnit * 3
        onDropped: drop => section.add(drop.urls)

        Rectangle {
            anchors.fill: parent
            color: "transparent"
            border.width: parent.containsDrag ? 2 : 1
            border.color: parent.containsDrag ? KanteStyle.focusColor : KanteStyle.mutedTextColor
        }
        QQC2.Label {
            anchors.centerIn: parent
            color: KanteStyle.mutedTextColor
            text: section.texts.t("locations.photoDrop")
        }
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
