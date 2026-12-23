import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// N-54: one distribution list: its name, who is on it (one undo step per tick) and the mail
// addresses to the clipboard.
//
//  ┌ NAME [Kamera        ]  [Übernehmen] [Löschen …] ┐
//  │ PERSONEN   [x] Jo Berg   [ ] Lena Weber         │
//  │ AGENTUREN  [x] Nordlicht                        │
//  │ [Adressen kopieren]                             │
//  └─────────────────────────────────────────────────┘
ColumnLayout {
    id: editor

    required property var texts
    required property var controller
    /// The list, `{ id, name, persons, agencies, addresses }`; null for a new one.
    property var item: null
    property var persons: []
    property var agencies: []
    /// Whether the addresses of the shown list were copied.
    property bool copied: false

    signal done(var result)

    spacing: Kirigami.Units.largeSpacing

    onItemChanged: copied = false

    // Ticks or unticks `id` among the members of `kind` ("persons" or "agencies").
    function toggle(kind, id) {
        const members = { persons: item.persons.slice(), agencies: item.agencies.slice() }
        const at = members[kind].indexOf(id)
        if (at < 0) {
            members[kind].push(id)
        } else {
            members[kind].splice(at, 1)
        }
        controller.setListMembers(item.id, JSON.stringify(members.persons), JSON.stringify(members.agencies))
    }

    function copy() {
        clipboard.text = item.addresses
        clipboard.selectAll()
        clipboard.copy()
        copied = true
    }

    EditorPane {
        objectName: "listName"
        Layout.fillWidth: true
        texts: editor.texts
        controller: editor.controller
        item: editor.item
        title: texts.t(item ? "team.editList" : "team.newList")
        applyText: texts.t(item ? "form.apply" : "form.add")
        canApply: listNameField.text.trim() !== ""
        removeQuestion: item ? texts.t("remove.list", { name: item.name }) : ""
        values: function () { return [item.name] }
        load: function () { listNameField.text = item ? item.name : "" }
        submit: function () {
            return item ? controller.renameList(item.id, listNameField.text)
                        : controller.addList(listNameField.text)
        }
        remove: function () { return controller.removeList(item.id) }
        onDone: result => editor.done(result)

        KanteSectionLabel { text: editor.texts.t("field.name") }
        KanteTextField {
            id: listNameField
            objectName: "listNameField"
            Layout.fillWidth: true
            Accessible.name: editor.texts.t("field.name")
        }
    }

    Repeater {
        model: [{ kind: "persons", label: "team.persons" }, { kind: "agencies", label: "team.agencies" }]
        delegate: ColumnLayout {
            id: group

            required property var modelData
            readonly property var entries: modelData.kind === "persons" ? editor.persons : editor.agencies

            visible: editor.item !== null && entries.length > 0
            Layout.fillWidth: true

            KanteSectionLabel { text: editor.texts.t(group.modelData.label) }
            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Repeater {
                    model: group.entries
                    delegate: QQC2.CheckBox {
                        id: tick

                        required property var modelData

                        objectName: "member." + modelData.id
                        text: modelData.name
                        Accessible.name: text
                        checked: editor.item !== null && editor.item[group.modelData.kind].indexOf(modelData.id) >= 0
                        onClicked: editor.toggle(group.modelData.kind, modelData.id)

                        KanteCheckSkin {
                            control: tick
                            shape: KanteCheckSkin.Shape.Box
                        }
                    }
                }
            }
        }
    }

    KanteButton {
        objectName: "copyAddresses"
        visible: editor.item !== null
        enabled: editor.item !== null && editor.item.addresses !== ""
        text: editor.texts.t("team.copyAddresses")
        onClicked: editor.copy()
    }
    QQC2.Label {
        objectName: "copyNote"
        visible: editor.item !== null && (editor.copied || editor.item.addresses === "")
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: editor.texts.t(editor.item && editor.item.addresses === "" ? "team.noAddresses" : "team.copied")
    }

    // The clipboard has no QML object; a hidden field copies.
    TextInput {
        id: clipboard
        objectName: "listClipboard"
        visible: false
    }
}
