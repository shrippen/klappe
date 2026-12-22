import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// A photo large, over the window; arrows and the arrow keys go through them, Escape closes.
QQC2.Popup {
    id: viewer

    required property var texts
    property var urls: []
    property int index: 0

    function show(at) {
        index = at
        open()
    }

    function step(by) {
        index = Math.max(0, Math.min(urls.length - 1, index + by))
    }

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    width: parent ? parent.width - Kirigami.Units.gridUnit * 4 : 0
    height: parent ? parent.height - Kirigami.Units.gridUnit * 4 : 0
    modal: true
    focus: true

    contentItem: ColumnLayout {
        focus: true
        Keys.onLeftPressed: viewer.step(-1)
        Keys.onRightPressed: viewer.step(1)

        Image {
            objectName: "large"
            Layout.fillWidth: true
            Layout.fillHeight: true
            source: viewer.visible && viewer.index < viewer.urls.length ? viewer.urls[viewer.index] : ""
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }
        RowLayout {
            Layout.alignment: Qt.AlignHCenter

            KanteButton {
                enabled: viewer.index > 0
                text: viewer.texts.t("locations.photoPrevious")
                onClicked: viewer.step(-1)
            }
            KanteButton {
                enabled: viewer.index < viewer.urls.length - 1
                text: viewer.texts.t("locations.photoNext")
                onClicked: viewer.step(1)
            }
            KanteButton {
                text: viewer.texts.t("locations.photoClose")
                onClicked: viewer.close()
            }
        }
    }
}
