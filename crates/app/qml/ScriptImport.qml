import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante

// "Load screenplay …": the file dialog for a Fountain file. A project that has a screenplay
// is asked first; the file replaces the text, and nothing is saved by it. The register follows
// the book at once; a report says how many scenes were found, and offers the open questions.
Item {
    id: imp

    required property var texts
    required property var controller
    readonly property alias dialog: ask
    readonly property alias picker: picker
    readonly property alias report: report
    /// The counts of the last import, `{ scenes, created, pending, notInBook, stylesLost,
    /// marksLost, layoutLost, unknownLost, titleLost }`.
    property var counts: ({ scenes: 0, created: 0, pending: 0, notInBook: 0, stylesLost: 0,
                            marksLost: 0, layoutLost: 0, unknownLost: 0, titleLost: 0 })

    // "Nicht übernommen: Lesezeichen 3, Formatierung 2": the parts of a Fade In file that
    // have no place in the book, only those that were lost; empty when none.
    function lostText() {
        const parts = [["script.lostMarks", counts.marksLost], ["script.lostLayout", counts.layoutLost],
                       ["script.lostUnknown", counts.unknownLost], ["script.lostTitle", counts.titleLost]]
            .filter(p => p[1] > 0)
            .map(p => texts.t(p[0], { count: p[1] }))
        return parts.length === 0 ? "" : texts.t("script.reportLost", { list: parts.join(", ") })
    }

    // "14 Szenen erkannt · 3 neu · 2 Fragen", with the singular for one scene or question.
    function countsText() {
        const one = (n, single, many) => n === 1 ? texts.t(single) : texts.t(many, { count: n })
        return [one(counts.scenes, "script.reportScenes1", "script.reportScenes"),
                texts.t("script.reportNew", { count: counts.created }),
                one(counts.pending, "script.reportQuestion1", "script.reportQuestions")].join(" · ")
    }

    /// The open questions were asked for.
    signal questionsRequested()

    /// Asks (only for a project with a screenplay), then offers the file dialog.
    function start() {
        if (controller.scriptText.trim() === "") {
            picker.open()
            return
        }
        ask.open()
    }

    /// Imports the file and reports; a refused file is on the status line only.
    function load(path) {
        if (!controller.importScript(path)) {
            return
        }
        counts = JSON.parse(controller.importReport)
        report.open()
    }

    KanteDialog {
        id: ask
        objectName: "importAsk"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        title: imp.texts.t("script.import")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: imp.texts.t("script.importReplace")
        rejectText: imp.texts.t("form.cancel")
        onAccepted: picker.open()
        QQC2.Label {
            width: parent ? parent.width : implicitWidth
            wrapMode: Text.WordWrap
            color: KanteStyle.textColor
            text: imp.texts.t("script.importAsk")
        }
    }

    AppFileDialog {
        id: picker
        returnTo: imp.Window.window
        title: imp.texts.t("script.importPick")
        nameFilters: [imp.texts.t("script.filter")]
        onAccepted: imp.load(selectedFile.toString())
    }

    KanteDialog {
        id: report
        objectName: "importReport"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        title: imp.texts.t("script.reportTitle")
        standardButtons: imp.counts.pending > 0 ? QQC2.Dialog.Ok | QQC2.Dialog.Close : QQC2.Dialog.Close
        acceptText: imp.texts.t("script.reportAsk")
        rejectText: imp.texts.t(imp.counts.pending > 0 ? "book.later" : "menu.close")
        onAccepted: imp.questionsRequested()
        ColumnLayout {
            width: parent ? parent.width : implicitWidth
            QQC2.Label {
                objectName: "reportCounts"
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: KanteStyle.textColor
                text: imp.countsText()
            }
            QQC2.Label {
                objectName: "reportGone"
                Layout.fillWidth: true
                visible: imp.counts.notInBook > 0
                wrapMode: Text.WordWrap
                color: KanteStyle.textColor
                text: imp.texts.t("script.reportGone", { count: imp.counts.notInBook })
            }
            QQC2.Label {
                objectName: "reportStyles"
                Layout.fillWidth: true
                visible: imp.counts.stylesLost > 0
                wrapMode: Text.WordWrap
                color: KanteStyle.textColor
                text: imp.counts.stylesLost === 1 ? imp.texts.t("script.reportStyles1")
                    : imp.texts.t("script.reportStyles", { count: imp.counts.stylesLost })
            }
            QQC2.Label {
                objectName: "reportLost"
                Layout.fillWidth: true
                visible: text !== ""
                wrapMode: Text.WordWrap
                color: KanteStyle.textColor
                text: imp.lostText()
            }
        }
    }
}
