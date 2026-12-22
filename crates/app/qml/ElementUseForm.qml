import QtQuick
import QtQuick.Layouts
import Kante

// K-66: how many of an element the scene needs and what to know about them; both empty says
// nothing. Enter in a field accepts.
FormDialog {
    id: form

    property string scene: ""
    property string element: ""
    property string name: ""

    title: texts.t("sheet.useTitle", { name: name })

    // Asks about `used`, `{ id, name, count, note }`, in `scene`. The scene is kept: the assistant
    // can switch the shown one while the form is open.
    function show(scene, used) {
        form.scene = scene
        form.element = used.id
        form.name = used.name
        countField.text = used.count === null ? "" : used.count
        noteField.text = used.note
        open()
    }

    onOpened: countField.forceActiveFocus()

    submit: function () {
        return controller.setElementUse(form.scene, form.element, countField.text, noteField.text)
    }

    KanteSectionLabel { text: form.texts.t("sheet.useCount") }
    KanteTextField {
        id: countField
        objectName: "countField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("sheet.useCount")
        onAccepted: form.accept()
    }

    KanteSectionLabel { text: form.texts.t("sheet.useNote") }
    KanteTextField {
        id: noteField
        objectName: "noteField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("sheet.useNote")
        onAccepted: form.accept()
    }
}
