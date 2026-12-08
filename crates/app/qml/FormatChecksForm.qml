import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The format checks in the project dialog (K-23): one tick for each of the five. Each change
// goes to the controller at once; the project keeps the choice, and `klappe-cli script-check`
// follows it.
//
//   Formatprüfung
//   [x] Figur in Kleinschrift   [x] Klammer ohne Figur
//   [x] Doppelte Leerzeile      [x] Leerzeichen am Rand    [x] Kopf ohne Tageszeit
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// `Overview.format_checks`: `{ <name>: bool }`.
    required property var checks

    /// `controller.formatCheckList()` parsed: `{ name, key }` in the order shown.
    readonly property var list: JSON.parse(controller.formatCheckList())

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("project.formatChecks") }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: form.list

            QQC2.CheckBox {
                id: box
                required property var modelData
                objectName: "check_" + modelData.name
                text: form.texts.t("project.check." + modelData.key)
                checked: form.checks[modelData.name] !== false
                onToggled: {
                    form.controller.setFormatCheck(modelData.name, checked)
                    checked = Qt.binding(() => form.checks[modelData.name] !== false)
                }

                KanteCheckSkin {
                    control: box
                    shape: KanteCheckSkin.Shape.Box
                }
            }
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: form.texts.t("project.formatChecksHint")
    }
}
