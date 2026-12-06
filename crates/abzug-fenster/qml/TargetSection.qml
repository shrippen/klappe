import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1/F3: the targets with the free space of each; one that is not there (the disk is
// unplugged) is marked.
ColumnLayout {
    id: section

    required property var controller
    required property var texts
    required property bool locked
    signal pickFolder()

    readonly property var targets: JSON.parse(controller.targetsJson)

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: section.texts.t("target.title")
        rule: true
    }

    QQC2.Label {
        objectName: "targetNone"
        Layout.fillWidth: true
        visible: section.targets.length === 0
        text: section.texts.t("target.none")
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
    }

    Repeater {
        model: section.targets

        RowLayout {
            id: row

            required property var modelData
            required property int index

            Layout.fillWidth: true
            spacing: KanteStyle.unit(8)

            QQC2.Label {
                objectName: "targetPath"
                Layout.fillWidth: true
                text: row.modelData.path
                elide: Text.ElideMiddle
            }
            QQC2.Label {
                objectName: "targetState"
                color: row.modelData.missing ? KanteStyle.negativeTextColor : KanteStyle.mutedTextColor
                text: row.modelData.missing
                    ? section.texts.t("target.missing")
                    : (row.modelData.free === null ? ""
                        : section.texts.t("target.free", {size: section.texts.bytes(row.modelData.free)}))
            }
            KanteButton {
                objectName: "targetRemove"
                text: section.texts.t("target.remove")
                emphasis: KanteButton.Emphasis.Quiet
                size: KanteButton.Size.Small
                enabled: !section.locked
                onClicked: section.controller.removeTarget(row.index)
            }
        }
    }

    KanteButton {
        objectName: "targetAdd"
        text: section.texts.t("target.add")
        enabled: !section.locked
        onClicked: section.pickFolder()
    }
}
