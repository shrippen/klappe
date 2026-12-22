import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// The field template the phones ask on set (LF-45): per level the fields, each one switched on
// or off, required, carried over from the previous take; a field of the project's own can be
// removed, a new one added. Every change is sent as `edit({ action, … })`, display and input only.
//
//  TAKE
//  [x] ISO              Zahl     [ ] Pflicht  [x] Übernehmen
//  [x] Notiz            Text     [ ] Pflicht  [ ] Übernehmen  [x]
ColumnLayout {
    id: section

    required property var texts
    /// The fields of `fromSetConfigJson`.
    property var fields: []

    /// A change of the template: `{ action: …, … }` for the controller's `editSet`.
    signal edit(var action)

    /// The levels a field is added to, and the kinds a field of one's own can have.
    property var levels: []
    property var kinds: []
    /// What the two boxes stand for. A box falls back to its first entry when its list comes
    /// anew (a project opened after the window), so the choice is kept here.
    property string chosenLevel: "take"
    property string chosenKind: "check"

    // The rows follow `fields` in place: a click on a switch changes the list, and a row built
    // anew would drop the click's release.
    ListModel { id: rows }

    function follow() {
        ListRows.follow(rows, fields.map((f, i) => ({
            key: f.id,
            level: f.level,
            label: f.label,
            kindText: f.kind_text,
            on: f.enabled,
            mandatory: f.required,
            carried: f.carry,
            own: f.own,
            first: i === 0 || fields[i - 1].level !== f.level
        })))
    }

    onFieldsChanged: follow()
    Component.onCompleted: follow()

    function add() {
        const name = nameField.text.trim()
        if (name === "") {
            return
        }
        edit({ action: "add_field", level: levelBox.currentValue, label: name, kind: { type: kindBox.currentValue } })
        nameField.text = ""
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("set.template") }

    Repeater {
        model: rows
        delegate: ColumnLayout {
            id: row

            required property string key
            required property string level
            required property string label
            required property string kindText
            required property bool on
            required property bool mandatory
            required property bool carried
            required property bool own
            required property bool first

            objectName: "setField_" + key
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                visible: row.first
                Layout.topMargin: Kirigami.Units.smallSpacing
                font.bold: true
                color: KanteStyle.mutedTextColor
                text: section.texts.t("vfx.level." + row.level)
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                KanteSwitch {
                    objectName: "setEnabled"
                    Layout.fillWidth: true
                    Layout.minimumWidth: 0
                    text: row.label
                    checked: row.on
                    onToggled: {
                        section.edit({ action: "switch_field", id: row.key, switch: "enabled", on: checked })
                        // The switch flipped itself, which dropped the binding to the row.
                        checked = Qt.binding(() => row.on)
                    }
                }
                QQC2.Label {
                    color: KanteStyle.mutedTextColor
                    text: row.kindText
                }
                QQC2.CheckBox {
                    id: requiredBox
                    objectName: "setRequired"
                    text: section.texts.t("set.required")
                    checked: row.mandatory
                    onToggled: {
                        section.edit({ action: "switch_field", id: row.key, switch: "required", on: checked })
                        checked = Qt.binding(() => row.mandatory)
                    }

                    KanteCheckSkin {
                        control: requiredBox
                        shape: KanteCheckSkin.Shape.Box
                    }
                }
                QQC2.CheckBox {
                    id: carryBox
                    objectName: "setCarry"
                    visible: row.level === "take"
                    text: section.texts.t("set.carry")
                    checked: row.carried
                    onToggled: {
                        section.edit({ action: "switch_field", id: row.key, switch: "carry", on: checked })
                        checked = Qt.binding(() => row.carried)
                    }

                    KanteCheckSkin {
                        control: carryBox
                        shape: KanteCheckSkin.Shape.Box
                    }
                }
                KanteToolButton {
                    objectName: "setRemoveField"
                    visible: row.own
                    display: QQC2.AbstractButton.IconOnly
                    icon.name: "window-close"
                    text: section.texts.t("set.removeField", { name: row.label })
                    Accessible.name: text
                    onClicked: section.edit({ action: "remove_field", id: row.key })
                }
            }
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteTextField {
            id: nameField
            objectName: "setFieldName"
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            placeholderText: section.texts.t("set.addField")
            Accessible.name: section.texts.t("set.addField")
            onAccepted: section.add()
        }
        KanteComboBox {
            id: levelBox
            objectName: "setFieldLevel"
            Accessible.name: section.texts.t("set.level")
            textRole: "text"
            valueRole: "value"
            model: section.levels.map(l => ({ value: l, text: section.texts.t("vfx.level." + l) }))
            onModelChanged: currentIndex = section.levels.indexOf(section.chosenLevel)
            onActivated: index => section.chosenLevel = section.levels[index]
        }
        KanteComboBox {
            id: kindBox
            objectName: "setFieldKind"
            Accessible.name: section.texts.t("set.kind")
            textRole: "text"
            valueRole: "value"
            model: section.kinds.map(k => ({ value: k, text: section.texts.t("vfx.kind." + k) }))
            onModelChanged: currentIndex = section.kinds.indexOf(section.chosenKind)
            onActivated: index => section.chosenKind = section.kinds[index]
        }
        KanteButton {
            objectName: "setFieldAdd"
            text: section.texts.t("set.add")
            onClicked: section.add()
        }
    }
}
