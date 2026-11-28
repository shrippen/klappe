import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The header's status line: the controller's message, else "not saved". A written file's message
// ends with its folder ("PDF gespeichert: szene.pdf in /home/…"): the line has room for part of
// it, so the folder is cut in the middle, and the whole path is the tooltip and the accessible
// description.
Kirigami.Heading {
    id: line

    required property var controller
    required property var texts

    readonly property string message: controller.status !== "" ? controller.status : (controller.dirty ? texts.t("menu.unsaved") : "")
    readonly property string file: controller.statusPath
    readonly property string folder: file.slice(0, Math.max(file.lastIndexOf("/"), file.lastIndexOf("\\")))
    readonly property bool placed: folder !== "" && controller.status.endsWith(folder)
    readonly property string fore: placed ? message.slice(0, message.length - folder.length) : ""
    readonly property real room: Kirigami.Units.gridUnit * (placed ? 22 : 10)

    objectName: "status"
    Layout.maximumWidth: room
    level: 5
    elide: Text.ElideRight
    color: KanteStyle.mutedTextColor
    text: placed ? fore + folderMetrics.elidedText : message
    visible: controller.loaded && text !== ""
    Accessible.description: file

    TextMetrics {
        id: foreMetrics
        font: line.font
        text: line.fore
    }
    TextMetrics {
        id: folderMetrics
        font: line.font
        elide: Qt.ElideMiddle
        elideWidth: Math.max(0, line.room - foreMetrics.advanceWidth)
        text: line.folder
    }

    // What the width cuts off shows whole on hover; a written file shows its whole path.
    HoverHandler { id: hover }
    QQC2.ToolTip.text: placed ? file : text
    QQC2.ToolTip.visible: hover.hovered && (truncated || placed)
    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
}
