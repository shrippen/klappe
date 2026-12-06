import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1: the project, optional. The folder must hold projekt.toml; the report goes there.
ColumnLayout {
    id: section

    required property var controller
    required property var texts
    required property bool locked
    signal pickFolder()

    readonly property var project: JSON.parse(controller.projectJson)

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: section.texts.t("project.title")
        rule: true
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        QQC2.Label {
            objectName: "projectPath"
            Layout.fillWidth: true
            text: section.project ? section.project.path : section.texts.t("project.none")
            elide: Text.ElideMiddle
            color: section.project ? KanteStyle.textColor : KanteStyle.mutedTextColor
        }
        KanteButton {
            objectName: "projectPick"
            text: section.texts.t("project.pick")
            enabled: !section.locked
            onClicked: section.pickFolder()
        }
        KanteButton {
            objectName: "projectClear"
            text: section.texts.t("project.clear")
            emphasis: KanteButton.Emphasis.Quiet
            visible: section.project !== null
            enabled: !section.locked
            onClicked: section.controller.setProject("")
        }
    }

    QQC2.Label {
        objectName: "projectInvalid"
        Layout.fillWidth: true
        visible: section.project !== null && !section.project.valid
        text: section.texts.t("project.invalid")
        wrapMode: Text.WordWrap
        color: KanteStyle.negativeTextColor
    }
}
