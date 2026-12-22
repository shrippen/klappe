import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// The filters the phones offer (LF-45): a name and its strengths, typed with commas between.
// Taken when the field loses the keyboard; changes go out as `edit({ action, … })`.
ColumnLayout {
    id: section

    required property var texts
    /// The filters of `fromSetConfigJson`.
    property var filters: []
    property int snaps: 0

    signal edit(var action)

    ListModel { id: rows }

    function follow() {
        ListRows.follow(rows, filters.map(f => ({
            key: f.id,
            name: f.name,
            strengths: f.strengths.join("; ")
        })))
    }

    onFiltersChanged: follow()
    Component.onCompleted: follow()

    function send(row, name, strengths) {
        if (name.trim() === "") {
            snaps++
            return
        }
        const list = strengths.split(";").map(s => s.trim()).filter(s => s !== "")
        edit({ action: "edit_filter", id: row.key, name: name, strengths: list })
    }

    function add() {
        if (addField.text.trim() === "") {
            return
        }
        edit({ action: "add_filter", name: addField.text })
        addField.text = ""
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("set.filters") }

    Repeater {
        model: rows
        delegate: RowLayout {
            id: row

            required property string key
            required property string name
            required property string strengths

            objectName: "setFilter_" + key
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            function save() {
                section.send(row, nameField.text, strengthsField.text)
            }

            KanteTextField {
                id: nameField
                objectName: "setFilterName"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Accessible.name: section.texts.t("set.filterName")
                text: { section.snaps; return row.name }
                onEditingFinished: row.save()
            }
            KanteTextField {
                id: strengthsField
                objectName: "setFilterStrengths"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Accessible.name: section.texts.t("set.filterStrengths")
                placeholderText: section.texts.t("set.filterStrengths")
                text: { section.snaps; return row.strengths }
                onEditingFinished: row.save()
            }
            KanteToolButton {
                objectName: "setRemoveFilter"
                display: QQC2.AbstractButton.IconOnly
                icon.name: "window-close"
                text: section.texts.t("set.removeFilter", { name: row.name })
                Accessible.name: text
                onClicked: section.edit({ action: "remove_filter", id: row.key })
            }
        }
    }

    KanteTextField {
        id: addField
        objectName: "setFilterAdd"
        Layout.fillWidth: true
        placeholderText: section.texts.t("set.addFilter")
        Accessible.name: section.texts.t("set.filters")
        onAccepted: section.add()
    }
}
