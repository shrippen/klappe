import QtQuick
import QtQuick.Layouts
import Kante

// D-79: what the board asks for in words: a version's name, a day's date, unit and kind, a free
// line's words and time. Each calls `done` with the answer on OK; a refusal keeps the dialog open.
Item {
    id: dialogs

    required property var texts
    required property var controller

    property var _done: () => true

    readonly property var dayKinds: ["shoot", "off", "travel"]

    // The name of a version, `name` as offered.
    function askName(title, name, done) {
        _done = done
        nameDialog.title = title
        nameField.text = name
        nameDialog.open()
    }

    // The date (`YYYY-MM-DD` or null), unit and kind of a day.
    function askDay(day, done) {
        _done = done
        const parts = day.date ? day.date.split("-").map(Number) : null
        dateField.pick(parts ? new Date(parts[0], parts[1] - 1, parts[2]) : null)
        unitBox.value = day.unit
        kindBox.currentIndex = dayKinds.indexOf(day.kind)
        dayDialog.open()
    }

    // A free line of `kind`: `line` as offered, `done` gets note, duration and print switch.
    function askLine(kind, line, done) {
        _done = done
        lineDialog.kind = kind
        noteField.text = line.note || ""
        durationField.text = line.duration || ""
        noPrintSwitch.checked = line.no_print === true
        lineDialog.open()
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
                                    unitBox.value, dialogs.dayKinds[kindBox.currentIndex])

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
        KanteSectionLabel { text: dialogs.texts.t("schedule.dayKind") }
        KanteComboBox {
            id: kindBox
            objectName: "kindBox"
            Layout.fillWidth: true
            model: dialogs.dayKinds.map(kind => dialogs.texts.t("schedule.kind." + kind))
            Accessible.name: dialogs.texts.t("schedule.dayKind")
        }
    }

    FormDialog {
        id: lineDialog
        objectName: "lineDialog"

        property string kind: "move"
        readonly property string words: dialogs.texts.t(kind === "banner" ? "schedule.text" : "schedule.note")

        texts: dialogs.texts
        controller: dialogs.controller
        title: dialogs.texts.t("schedule." + kind)
        submit: () => dialogs._done({ note: noteField.text, duration: durationField.text,
                                      no_print: noPrintSwitch.checked })
        onOpened: noteField.forceActiveFocus()

        KanteTextField {
            id: noteField
            objectName: "noteField"
            Layout.fillWidth: true
            placeholderText: lineDialog.words
            Accessible.name: lineDialog.words
            onAccepted: lineDialog.accept()
        }
        KanteTextField {
            id: durationField
            objectName: "durationField"
            Layout.fillWidth: true
            placeholderText: dialogs.texts.t("schedule.duration")
            Accessible.name: dialogs.texts.t("schedule.duration")
            onAccepted: lineDialog.accept()
        }
        KanteSwitch {
            id: noPrintSwitch
            objectName: "noPrintSwitch"
            text: dialogs.texts.t("schedule.noPrint")
        }
    }
}
