import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// The lenses the phones offer (LF-44, LF-45): name, focal length, optics and, for an own
// squeeze, the factor. A name or number is taken when it loses the keyboard, a choice at once.
// Changes go out as `edit({ action, … })`.
ColumnLayout {
    id: section

    required property var texts
    /// The lenses of `fromSetConfigJson`.
    property var lenses: []
    /// The optics a lens can have, in the order offered.
    readonly property var optics: ["spherical", "anamorphic_133", "anamorphic_2", "custom_squeeze"]
    /// Counts refused entries, so a field snaps back to the lens.
    property int snaps: 0

    signal edit(var action)

    // In place, like the template's rows.
    ListModel { id: rows }

    function numberText(value) {
        return value === null ? "" : texts.num(value, 3)
    }

    function follow() {
        ListRows.follow(rows, lenses.map(l => ({
            key: l.id,
            name: l.name,
            focal: numberText(l.focal_mm),
            optics: l.optics,
            squeeze: numberText(l.squeeze)
        })))
    }

    onLensesChanged: follow()
    Component.onCompleted: follow()

    // A number as typed: empty is none, a comma is a point; `undefined` for text that is none.
    function parseNumber(text) {
        const trimmed = text.trim()
        if (trimmed === "") {
            return null
        }
        const value = Number(trimmed.replace(",", "."))
        return isNaN(value) ? undefined : value
    }

    function send(row, name, focal, optics, squeeze) {
        const focalMm = parseNumber(focal)
        const factor = parseNumber(squeeze)
        if (name.trim() === "" || focalMm === undefined || factor === undefined) {
            snaps++
            return
        }
        edit({ action: "edit_lens", id: row.key, name: name, focal_mm: focalMm, optics: optics, squeeze: factor })
    }

    function add() {
        if (addField.text.trim() === "") {
            return
        }
        edit({ action: "add_lens", name: addField.text })
        addField.text = ""
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("set.lenses") }

    Repeater {
        model: rows
        delegate: RowLayout {
            id: row

            required property string key
            required property string name
            required property string focal
            required property string optics
            required property string squeeze

            objectName: "setLens_" + key
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            function save() {
                section.send(row, nameField.text, focalField.text, opticsBox.currentValue, squeezeField.text)
            }

            KanteTextField {
                id: nameField
                objectName: "setLensName"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Accessible.name: section.texts.t("set.lensName")
                text: { section.snaps; return row.name }
                onEditingFinished: row.save()
            }
            KanteTextField {
                id: focalField
                objectName: "setLensFocal"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                Accessible.name: section.texts.t("set.lensFocal")
                placeholderText: section.texts.t("set.lensFocal")
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                text: { section.snaps; return row.focal }
                onEditingFinished: row.save()
            }
            KanteComboBox {
                id: opticsBox
                objectName: "setLensOptics"
                Accessible.name: section.texts.t("set.lensOptics")
                textRole: "text"
                valueRole: "value"
                model: section.optics.map(o => ({ value: o, text: section.texts.t("vfx.optics." + o) }))
                currentIndex: section.optics.indexOf(row.optics)
                onActivated: row.save()
            }
            KanteTextField {
                id: squeezeField
                objectName: "setLensSqueeze"
                visible: opticsBox.currentValue === "custom_squeeze"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 5
                Accessible.name: section.texts.t("set.lensSqueeze")
                placeholderText: section.texts.t("set.lensSqueeze")
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                text: { section.snaps; return row.squeeze }
                onEditingFinished: row.save()
            }
            KanteToolButton {
                objectName: "setRemoveLens"
                display: QQC2.AbstractButton.IconOnly
                icon.name: "window-close"
                text: section.texts.t("set.removeLens", { name: row.name })
                Accessible.name: text
                onClicked: section.edit({ action: "remove_lens", id: row.key })
            }
        }
    }

    KanteTextField {
        id: addField
        objectName: "setLensAdd"
        Layout.fillWidth: true
        placeholderText: section.texts.t("set.addLens")
        Accessible.name: section.texts.t("set.lenses")
        onAccepted: section.add()
    }
}
