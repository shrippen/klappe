import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante

// K-18: the treatment as PDF. Only the paper is asked, then the file; the paper starts from the
// project's, which stays as it is. Cancelling either step writes nothing.
//
//   request() → Papier → file dialog → controller.exportTreatment("a4", file)
FormDialog {
    id: dialog

    /// The papers offered, `{ id, label }` each.
    property var papers: []
    /// The project's paper for the screenplay, as an id; the dialog starts from it.
    property string projectPaper: ""
    property string paper: "a4"

    title: texts.t("script.treatmentTitle")
    acceptText: texts.t("export.next")

    function request() {
        if (projectPaper !== "") {
            paper = projectPaper
        }
        open()
    }

    function suggestion() {
        return controller.scriptFile("pdf")
    }

    // The file was chosen: writes.
    function save(url) {
        return controller.exportTreatment(paper, url)
    }

    submit: function () {
        files.currentFile = suggestion()
        files.open()
        return true
    }

    PaperChoice {
        Layout.fillWidth: true
        texts: dialog.texts
        papers: dialog.papers
        paper: dialog.paper
        onPicked: paper => dialog.paper = paper
    }

    readonly property var hostWindow: dialog.parent ? dialog.parent.Window.window : null

    AppFileDialog {
        id: files
        objectName: "files"
        parentWindow: dialog.hostWindow
        fileMode: FileDialog.SaveFile
        title: dialog.texts.t("script.treatmentPick")
        nameFilters: [dialog.texts.t("script.pdfFilter")]
        defaultSuffix: "pdf"
        onAccepted: dialog.save(selectedFile.toString())
    }
}
