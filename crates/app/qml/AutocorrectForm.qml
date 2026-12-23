import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// What typing in the screenplay corrects (K-25), with the screenplay's setup: one tick for each
// rule, kept with the project.
//
//   Autokorrektur
//   [x] Typografische Anführungszeichen   [x] ... zu …   [x] -- zu Gedankenstrich
//   [x] DIe zu Die                        [x] Keine doppelten Leerzeichen
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// `Overview.script.autocorrect`: `{ <rule>: bool }`.
    required property var rules

    /// The keys of `[autocorrect]`, in the order shown.
    readonly property var names: ["quotes", "ellipsis", "dash", "capitals", "spaces"]

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("project.autocorrect") }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        Repeater {
            model: form.names

            QQC2.CheckBox {
                id: box
                required property string modelData
                objectName: "autocorrect_" + modelData
                text: form.texts.t("project.correct." + modelData)
                checked: form.rules[modelData] !== false
                onToggled: {
                    form.controller.setAutocorrect(modelData, checked)
                    checked = Qt.binding(() => form.rules[modelData] !== false)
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
        text: form.texts.t("project.autocorrectHint")
    }
}
