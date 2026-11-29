import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The project's VFX checklist (LH-125, D-55): the points every shot picks its needs from, in
// their order. A name is a field that renames on Enter or when it loses the keyboard; a cross
// takes the point off, which the service refuses while a shot needs it (the reason shows here).
// A field at the end adds a point. The standard points show their name in the window's language.
ColumnLayout {
    id: section

    required property var texts
    required property var controller
    /// The list from the project view, `[{ id, name }]`.
    property var points: []

    /// Why the last change was refused; empty after a change that went through.
    property string refused: ""
    /// Counts refused renames, so a field snaps back to the name of the model.
    property int snaps: 0

    // A refusal's text is the status line's; the reason belongs beside the list.
    function settle(done) {
        if (done) {
            refused = ""
            return true
        }
        refused = controller.status
        controller.clearStatus()
        snaps++
        return false
    }

    function add() {
        if (field.text.trim() === "") {
            return
        }
        if (settle(controller.addVfxPoint(field.text) !== "")) {
            field.text = ""
        }
    }

    function rename(point, name) {
        if (name === point.name) {
            return
        }
        settle(controller.renameVfxPoint(point.id, name))
    }

    // The rows follow `points` in place: a new list (every project change makes one) must not
    // rebuild the rows, or a click on a cross that made the name field lose the keyboard is
    // lost with its button.
    ListModel { id: rows }

    function follow() {
        for (let i = rows.count - 1; i >= 0; i--) {
            if (!points.some(p => p.id === rows.get(i).pid)) {
                rows.remove(i)
            }
        }
        points.forEach((p, i) => {
            if (i < rows.count && rows.get(i).pid === p.id) {
                rows.setProperty(i, "label", p.name)
                return
            }
            rows.insert(i, { pid: p.id, label: p.name })
        })
    }

    onPointsChanged: follow()
    Component.onCompleted: follow()

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("vfx.title") }
    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: section.texts.t("vfx.hint")
    }

    Repeater {
        model: rows
        delegate: RowLayout {
            id: row

            required property string pid
            required property string label

            objectName: "vfxRow_" + pid
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteTextField {
                objectName: "vfxName"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Accessible.name: section.texts.t("vfx.title")
                text: { section.snaps; return row.label }
                onEditingFinished: section.rename({ id: row.pid, name: row.label }, text)
            }
            KanteToolButton {
                objectName: "vfxRemove"
                display: QQC2.AbstractButton.IconOnly
                icon.name: "window-close"
                text: section.texts.t("vfx.remove", { name: row.label })
                Accessible.name: text
                onClicked: section.settle(section.controller.removeVfxPoint(row.pid))
            }
        }
    }

    QQC2.Label {
        objectName: "vfxNone"
        Layout.fillWidth: true
        visible: section.points.length === 0
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: section.texts.t("vfx.none")
    }

    KanteCallout {
        objectName: "vfxError"
        Layout.fillWidth: true
        visible: section.refused !== ""
        kind: KanteCallout.Kind.Danger
        text: section.refused
    }

    KanteTextField {
        id: field
        objectName: "vfxAddField"
        Layout.fillWidth: true
        placeholderText: section.texts.t("vfx.add")
        Accessible.name: section.texts.t("vfx.title")
        onAccepted: section.add()
        onTextEdited: section.refused = ""
    }
}
