import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1: the folder template, with the path a file would get, and a fault shown at once; below it
// whether camera proxies go to their own folder.
ColumnLayout {
    id: section

    required property var controller
    required property var texts
    required property bool locked

    required property var preview
    readonly property var faultKeys: ({
        empty: "template.fault.empty",
        syntax: "template.fault.syntax",
        climbs: "template.fault.climbs",
        absolute: "template.fault.absolute"
    })

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: section.texts.t("template.title")
        rule: true
    }

    KanteTextField {
        objectName: "templateField"
        Layout.fillWidth: true
        enabled: !section.locked
        invalid: section.preview.fault !== null
        text: section.controller.templateText
        onTextEdited: section.controller.setTemplate(text)
    }

    QQC2.Label {
        objectName: "templateExample"
        Layout.fillWidth: true
        visible: section.preview.fault === null
        text: section.texts.t("template.example", {path: section.preview.example})
        elide: Text.ElideMiddle
    }

    QQC2.Label {
        objectName: "templateFault"
        Layout.fillWidth: true
        visible: section.preview.fault !== null
        text: section.preview.fault !== null ? section.texts.t(section.faultKeys[section.preview.fault]) : ""
        wrapMode: Text.WordWrap
        color: KanteStyle.negativeTextColor
    }

    QQC2.Label {
        Layout.fillWidth: true
        text: section.texts.t("template.hint")
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
    }

    KanteSwitch {
        objectName: "proxyFolder"
        enabled: !section.locked
        text: section.texts.t("proxy.folder")
        checked: section.controller.proxyFolder
        onToggled: section.controller.setProxies(checked)
    }

    QQC2.Label {
        Layout.fillWidth: true
        text: section.texts.t("proxy.hint")
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
    }
}
