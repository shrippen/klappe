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
    /// `Overview.format_checks`: `{ <key>: bool }`.
    required property var checks

    /// The keys of the checks, in the order shown.
    readonly property var keys: ["lowercase_character", "orphan_parenthetical", "double_blank",
                                 "edge_space", "heading_without_time"]

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("project.formatChecks") }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: form.keys

            QQC2.CheckBox {
                id: box
                required property string modelData
                objectName: "check_" + modelData
                text: form.texts.t("project.check." + modelData)
                checked: form.checks[modelData] !== false
                onToggled: {
                    form.controller.setFormatCheck(modelData, checked)
                    checked = Qt.binding(() => form.checks[modelData] !== false)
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
