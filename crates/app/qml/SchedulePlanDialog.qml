import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// N-03, N-05: the dialog of the rough plan (sort rules and days), of splitting a version's days
// anew (days only) and of the order of the scenes on no day (sort rules only). The preview in
// numbers follows every choice. A version whose days have dates is asked about once more.
Item {
    id: dialogs

    required property var texts
    required property var controller
    /// `scheduleJson`'s `choices`.
    property var choices: ({ sort_keys: [], rough_sort: [], measures: [] })

    /// "rough", "split" or "sort".
    property string mode: "rough"
    property string schedule: ""
    property var preview: null
    property var _done: () => true
    property var _asked: null

    readonly property var measure: choices.measures[measureBox.currentIndex] || null

    // A rough plan; `done` gets the `ScheduleEdit`.
    function askRough(done) {
        open("rough", "", done)
        sortRules.show(choices.rough_sort)
        refresh()
    }

    // The days of the version `id` anew.
    function askSplit(id, done) {
        open("split", id, done)
        refresh()
    }

    // The order of the scenes on no day, `keys` chosen; `done` gets the keys.
    function askSort(keys, done) {
        open("sort", "", done)
        sortRules.show(keys)
    }

    function open(what, id, done) {
        mode = what
        schedule = id
        _done = done
        preview = null
        measureBox.currentIndex = 0
        limitField.text = choices.measures.length > 0 ? choices.measures[0].limit : ""
        weekendSwitch.checked = false
        dialog.open()
    }

    // The `ScheduleEdit` the fields say.
    function edit() {
        const fields = { by: measure ? measure.name : "scenes", limit: limitField.text }
        if (mode === "rough") {
            return { RoughPlan: Object.assign({ name: texts.t("schedule.roughName"), sort: sortRules.chosen }, fields) }
        }
        return { SplitDays: Object.assign({ schedule: schedule, skip_weekends: weekendSwitch.checked }, fields) }
    }

    function refresh() {
        if (mode === "sort") {
            return
        }
        const found = controller.previewSchedule(JSON.stringify(edit()))
        preview = found ? JSON.parse(found) : null
    }

    function confirmed() {
        if (mode === "sort") {
            _done(sortRules.chosen)
            return true
        }
        // The project may have changed since the last input.
        refresh()
        if (preview && preview.dated) {
            _asked = edit()
            redate.open()
            return true
        }
        return _done(edit())
    }

    // The preview follows a change made while the dialog is open: a page break after typing,
    // another program.
    Connections {
        target: dialogs.controller
        enabled: dialog.visible
        function onSessionRevisionChanged() { dialogs.refresh() }
    }

    FormDialog {
        id: dialog
        objectName: "planDialog"
        texts: dialogs.texts
        controller: dialogs.controller
        title: dialogs.texts.t(dialogs.mode === "sort" ? "schedule.sortBy"
                               : "schedule." + dialogs.mode).replace("…", "")
        submit: () => dialogs.confirmed()

        QQC2.Label {
            visible: dialogs.mode !== "sort"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: dialogs.texts.t(dialogs.mode === "rough" ? "schedule.roughHint" : "schedule.splitHint")
        }
        KanteSectionLabel {
            visible: dialogs.mode === "rough"
            text: dialogs.texts.t("schedule.sortBy")
        }
        ScheduleSortRules {
            id: sortRules
            objectName: "sortRules"
            visible: dialogs.mode !== "split"
            Layout.fillWidth: true
            texts: dialogs.texts
            keys: dialogs.choices.sort_keys
            onPicked: dialogs.refresh()
        }

        ColumnLayout {
            visible: dialogs.mode !== "sort"
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: dialogs.texts.t("schedule.splitBy") }
            KanteComboBox {
                id: measureBox
                objectName: "measureBox"
                Layout.fillWidth: true
                Accessible.name: dialogs.texts.t("schedule.splitBy")
                model: dialogs.choices.measures.map(m => dialogs.texts.t("schedule.measure." + m.name))
                onActivated: {
                    limitField.text = dialogs.measure.limit
                    dialogs.refresh()
                }
            }
            KanteSectionLabel { text: limitField.label }
            KanteTextField {
                id: limitField
                objectName: "limitField"
                readonly property string label: dialogs.measure
                    ? dialogs.texts.t("schedule.limit." + dialogs.measure.name) : ""
                Layout.fillWidth: true
                Accessible.name: label
                onTextEdited: dialogs.refresh()
                onAccepted: dialog.accept()
            }
            KanteSwitch {
                id: weekendSwitch
                objectName: "weekendSwitch"
                visible: dialogs.mode === "split" && dialogs.preview !== null && dialogs.preview.dated
                text: dialogs.texts.t("schedule.skipWeekends")
                onToggled: dialogs.refresh()
            }
            QQC2.Label {
                objectName: "preview"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: {
                    const found = dialogs.preview
                    if (!found) {
                        return dialogs.texts.t("schedule.previewNone")
                    }
                    const lines = [dialogs.texts.t("schedule.preview", { n: found.days })]
                    if (found.without_length > 0) {
                        lines.push(dialogs.texts.t("schedule.withoutLength",
                                                   { n: found.without_length, value: found.fallback }))
                    }
                    if (found.struck > 0) {
                        lines.push(dialogs.texts.t("schedule.struck", { n: found.struck }))
                    }
                    return lines.join("\n")
                }
            }
            KanteCallout {
                objectName: "oversize"
                Layout.fillWidth: true
                visible: text !== ""
                kind: KanteCallout.Kind.Warn
                text: dialogs.preview && dialogs.preview.oversize.length > 0
                    ? dialogs.texts.t("schedule.oversize", { numbers: dialogs.preview.oversize.join(", ") }) : ""
            }
        }
    }

    KanteDialog {
        id: redate
        objectName: "redateDialog"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        title: dialogs.texts.t("schedule.redate")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: dialogs.texts.t("schedule.split").replace("…", "")
        rejectText: dialogs.texts.t("form.cancel")
        onAccepted: dialogs._done(dialogs._asked)
        // Back to the first dialog, with what was typed there; the project may have changed since.
        onRejected: {
            dialogs.refresh()
            dialog.open()
        }

        QQC2.Label {
            width: parent ? parent.width : implicitWidth
            wrapMode: Text.Wrap
            text: dialogs.texts.t("schedule.redateText")
        }
    }
}
