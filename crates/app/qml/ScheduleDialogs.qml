import QtQuick
import QtQuick.Layouts
import Kante

// D-79: what the board asks for in words: a version's name, a day's date and unit, the note of a
// move or break. Each calls `done` with the answer on OK; a refusal keeps the dialog open.
Item {
    id: dialogs

    required property var texts
    required property var controller

    property var _done: () => true

    // The name of a version, `name` as offered.
    function askName(title, name, done) {
        _done = done
        nameDialog.title = title
        nameField.text = name
        nameDialog.open()
    }

    // The date (`YYYY-MM-DD` or null) and unit of a day.
    function askDay(day, done) {
        _done = done
        const parts = day.date ? day.date.split("-").map(Number) : null
        dateField.pick(parts ? new Date(parts[0], parts[1] - 1, parts[2]) : null)
        unitBox.value = day.unit
        dayDialog.open()
    }

    // The note of a move or break, `kind`.
    function askNote(kind, note, done) {
        _done = done
        noteDialog.title = texts.t("schedule." + kind)
        noteField.text = note
        noteDialog.open()
    }

    FormDialog {
        id: nameDialog
        objectName: "nameDialog"
        texts: dialogs.texts
        controller: dialogs.controller
        submit: () => dialogs._done(nameField.text)
        onOpened: nameField.forceActiveFocus()

        KanteTextField {
            id: nameField
            objectName: "nameField"
            Layout.fillWidth: true
            placeholderText: dialogs.texts.t("schedule.name")
            Accessible.name: dialogs.texts.t("schedule.name")
            onAccepted: nameDialog.accept()
        }
    }

    FormDialog {
        id: dayDialog
        objectName: "dayDialog"
        texts: dialogs.texts
        controller: dialogs.controller
        title: dialogs.texts.t("schedule.editDay")
        typedFields: [dateField]
        submit: () => dialogs._done(dateField.date ? Qt.formatDate(dateField.date, "yyyy-MM-dd") : null,
                                    unitBox.value)

        KanteSectionLabel { text: dialogs.texts.t("schedule.date") }
        KanteDateField {
            id: dateField
            objectName: "dateField"
            format: dialogs.texts.t("version.dateFormat")
            todayText: dialogs.texts.t("schedule.today")
            Accessible.name: dialogs.texts.t("schedule.date")
        }
        KanteSectionLabel { text: dialogs.texts.t("schedule.unit") }
        KanteSpinBox {
            id: unitBox
            objectName: "unitBox"
            from: 1
            to: 255
            editable: true
            Accessible.name: dialogs.texts.t("schedule.unit")
        }
    }

    FormDialog {
        id: noteDialog
        objectName: "noteDialog"
        texts: dialogs.texts
        controller: dialogs.controller
        submit: () => dialogs._done(noteField.text)
        onOpened: noteField.forceActiveFocus()

        KanteTextField {
            id: noteField
            objectName: "noteField"
            Layout.fillWidth: true
            placeholderText: dialogs.texts.t("schedule.note")
            Accessible.name: dialogs.texts.t("schedule.note")
            onAccepted: noteDialog.accept()
        }
    }
}
