import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ScheduleData.js" as ScheduleData

// N-51 (D-80): when a person or a shooting location cannot be had. A month with the blocked days
// marked, below it the list. Each change is one `BlockedEdit`, one undo step.
//
//  ┌ ‹      März 2027      › ┐
//  │ MO DI MI DO FR SA SO    │   a click on a free day starts a new entry there, a drag one
//  │                         │   over its days
//  ├─────────────────────────┤
//  │ 15.03.2027 – 16.03.2027  10:00–12:00  Führung   [Ändern] [Löschen]
//  └ [Hinzufügen]
ColumnLayout {
    id: pane

    required property var texts
    required property var controller
    /// Whose times these are: "Person" or "Location", as `BlockedEdit` names them.
    required property string kind
    property string ownerId: ""
    /// The entries as the project has them: `{ from, to, start, end, title }`.
    property var times: []

    /// The month on view.
    property int year: new Date().getFullYear()
    property int month: new Date().getMonth() + 1
    /// The entry the dialog changes, as it was when it opened; `null` while it makes a new one.
    /// Not its place: the assistant or another device can change the list meanwhile.
    property var editing: null
    /// The list as it was then.
    property var listed: []
    /// Whose times the dialog changes.
    property string editedOwner: ""

    readonly property var blockedDays: ScheduleData.daysOf(times, year, month)

    spacing: Kirigami.Units.smallSpacing

    // Another owner: back to this month. Its list does not hold the entry being changed.
    onOwnerIdChanged: {
        if (editing) {
            dialog.close()
        }
        year = new Date().getFullYear()
        month = new Date().getMonth() + 1
    }

    function step(by) {
        const next = new Date(year, month - 1 + by, 1)
        year = next.getFullYear()
        month = next.getMonth() + 1
    }

    // `2027-03-15` of a day of the month on view.
    function isoOf(day) {
        return Qt.formatDate(new Date(year, month - 1, day), "yyyy-MM-dd")
    }

    // `2027-03-15` in the surface's language.
    function dayText(iso) {
        return Qt.formatDate(dateOf(iso), texts.t("version.dateFormat"))
    }

    function dateOf(iso) {
        const [y, m, d] = iso.split("-").map(Number)
        return new Date(y, m - 1, d)
    }

    function rangeText(time) {
        return time.from === time.to ? dayText(time.from)
            : texts.t("blocked.range", { from: dayText(time.from), to: dayText(time.to) })
    }

    // Where `editing` stands in the list now; -1 when it is not there.
    function editedPlace() {
        const now = times.map(t => JSON.stringify(t))
        const before = listed.map(t => JSON.stringify(t))
        const place = now.indexOf(JSON.stringify(editing))
        if (place >= 0 || now.length !== before.length) {
            return place
        }

        // Gone, but as many as before: changed elsewhere, if it is the only new one.
        const changed = now.filter(t => before.indexOf(t) < 0)
        return changed.length === 1 ? now.indexOf(changed[0]) : -1
    }

    function send(name, ownerId, fields) {
        const edit = {}
        const owner = {}
        owner[kind] = ownerId
        edit[name] = Object.assign({ owner: owner }, fields)
        return controller.editBlocked(JSON.stringify(edit))
    }

    // A new entry from the one day to the other, given in either order.
    function begin(one, other) {
        const [from, to] = [one, other].sort()
        editing = null
        editedOwner = ownerId
        dialog.fill({ from: from, to: to })
        dialog.open()
    }

    function change(index) {
        editing = times[index]
        listed = times
        editedOwner = ownerId
        dialog.fill(times[index])
        dialog.open()
    }

    KanteSectionLabel { text: pane.texts.t("blocked.title") }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.maximumWidth: Kirigami.Units.gridUnit * 20

        RowLayout {
            Layout.fillWidth: true

            KanteToolButton {
                objectName: "previousMonth"
                text: "‹"
                Accessible.name: pane.texts.t("blocked.previousMonth")
                onClicked: pane.step(-1)
            }
            QQC2.Label {
                objectName: "monthName"
                Layout.fillWidth: true
                horizontalAlignment: Text.AlignHCenter
                text: Qt.locale(pane.texts.t("blocked.locale")).standaloneMonthName(pane.month - 1) + " " + pane.year
                color: KanteStyle.strongTextColor
            }
            KanteToolButton {
                objectName: "nextMonth"
                text: "›"
                Accessible.name: pane.texts.t("blocked.nextMonth")
                onClicked: pane.step(1)
            }
        }
        KanteCalendarGrid {
            id: grid
            objectName: "blockedGrid"
            Layout.fillWidth: true
            Layout.preferredHeight: implicitHeight
            year: pane.year
            month: pane.month
            dayNames: pane.texts.t("blocked.weekdays").split(",")
            absences: pane.blockedDays
            sweepable: true
            onDaysSwept: (first, last) => pane.begin(pane.isoOf(first), pane.isoOf(last))
            onDayClicked: day => {
                if (pane.blockedDays.indexOf(day) < 0) {
                    pane.begin(pane.isoOf(day), pane.isoOf(day))
                }
            }
        }
    }

    Repeater {
        model: pane.times
        delegate: RowLayout {
            id: row

            required property var modelData
            required property int index
            readonly property string label: [pane.rangeText(modelData), ScheduleData.hoursText(pane.texts, modelData),
                                             modelData.title || ""].filter(s => s !== "").join(" · ")

            objectName: "blocked." + index
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "label"
                Layout.fillWidth: true
                text: row.label
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
            }
            KanteButton {
                objectName: "change"
                size: KanteButton.Size.Small
                text: pane.texts.t("blocked.change")
                Accessible.name: pane.texts.t("blocked.changeNamed", { name: row.label })
                onClicked: pane.change(row.index)
            }
            KanteButton {
                objectName: "removeTime"
                size: KanteButton.Size.Small
                text: pane.texts.t("blocked.remove")
                Accessible.name: pane.texts.t("blocked.removeNamed", { name: row.label })
                onClicked: pane.send("RemoveBlocked", pane.ownerId, { index: row.index })
            }
        }
    }
    QQC2.Label {
        objectName: "noTimes"
        visible: pane.times.length === 0
        color: KanteStyle.mutedTextColor
        text: pane.texts.t("blocked.none")
    }
    KanteButton {
        objectName: "addTime"
        text: pane.texts.t("blocked.add")
        onClicked: {
            const today = Qt.formatDate(new Date(), "yyyy-MM-dd")
            pane.begin(today, today)
        }
    }

    FormDialog {
        id: dialog
        objectName: "blockedDialog"
        texts: pane.texts
        controller: pane.controller
        title: pane.texts.t(pane.editing ? "blocked.edit" : "blocked.new")
        typedFields: [fromField, toField, startField, endField]
        submit: () => {
            const blocked = {
                from: fromField.date ? Qt.formatDate(fromField.date, "yyyy-MM-dd") : "",
                to: toField.date ? Qt.formatDate(toField.date, "yyyy-MM-dd") : "",
                start: ScheduleData.clock(startField.hour, startField.minute),
                end: ScheduleData.clock(endField.hour, endField.minute),
                title: titleField.text
            }
            // An entry deleted meanwhile comes back with what the dialog holds.
            const place = pane.editing ? pane.editedPlace() : -1
            return place < 0 ? pane.send("AddBlocked", pane.editedOwner, { blocked: blocked })
                : pane.send("ChangeBlocked", pane.editedOwner, { index: place, blocked: blocked })
        }

        function fill(time) {
            // `pick` also clears an unreadable text left from the last entry.
            fromField.pick(pane.dateOf(time.from))
            toField.pick(pane.dateOf(time.to))
            startField.pick(...ScheduleData.clockParts(time.start))
            endField.pick(...ScheduleData.clockParts(time.end))
            titleField.text = time.title || ""
        }

        KanteSectionLabel { text: pane.texts.t("blocked.from") }
        KanteDateField {
            id: fromField
            objectName: "fromField"
            format: pane.texts.t("version.dateFormat")
            todayText: pane.texts.t("schedule.today")
            dayNames: grid.dayNames
            Accessible.name: pane.texts.t("blocked.from")
        }
        KanteSectionLabel { text: pane.texts.t("blocked.to") }
        KanteDateField {
            id: toField
            objectName: "toField"
            format: pane.texts.t("version.dateFormat")
            todayText: pane.texts.t("schedule.today")
            dayNames: grid.dayNames
            Accessible.name: pane.texts.t("blocked.to")
        }
        KanteSectionLabel { text: pane.texts.t("blocked.hoursHint") }
        RowLayout {
            KanteTimeField {
                id: startField
                objectName: "startField"
                twelveHour: false
                hourText: pane.texts.t("blocked.hour")
                minuteText: pane.texts.t("blocked.minute")
                Accessible.name: pane.texts.t("blocked.start")
            }
            KanteTimeField {
                id: endField
                objectName: "endField"
                twelveHour: false
                hourText: pane.texts.t("blocked.hour")
                minuteText: pane.texts.t("blocked.minute")
                Accessible.name: pane.texts.t("blocked.end")
            }
        }
        KanteSectionLabel { text: pane.texts.t("blocked.name") }
        KanteTextField {
            id: titleField
            objectName: "titleField"
            Layout.fillWidth: true
            Accessible.name: pane.texts.t("blocked.name")
        }
    }
}
