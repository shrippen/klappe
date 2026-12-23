import QtQuick
import QtQuick.Dialogs
import Kante

// K-13: asks what the Word file of the screenplay holds, then where. Both are asked each time.
// Cancelling either step writes nothing. The folder of the last output is the controller's to
// offer.
//
//   request() → Szenennummern, Notizen als Kommentare → file dialog
//             → controller.exportScriptWord("shown", "left", file)
FormDialog {
    id: dialog

    property bool numbers: true
    property bool comments: false

    title: texts.t("script.wordTitle")
    acceptText: texts.t("export.next")

    function request() {
        open()
    }

    // The file dialog, offered the project's title.
    function pick() {
        files.currentFile = suggestion()
        files.open()
    }

    function suggestion() {
        return controller.scriptFile("docx")
    }

    // The file was chosen: writes.
    function save(url) {
        return controller.exportScriptWord(numbers ? "shown" : "hidden", comments ? "comments" : "left", url)
    }

    submit: function () {
        pick()
        return true
    }

    KanteSwitch {
        objectName: "numbers"
        text: dialog.texts.t("script.sceneNumbers")
        checked: dialog.numbers
        onToggled: dialog.numbers = checked
    }
    KanteSwitch {
        objectName: "comments"
        text: dialog.texts.t("script.wordComments")
        checked: dialog.comments
        onToggled: dialog.comments = checked
    }

    readonly property var hostWindow: dialog.parent ? dialog.parent.Window.window : null

    AppFileDialog {
        objectName: "files"
        id: files
        parentWindow: dialog.hostWindow
        fileMode: FileDialog.SaveFile
        title: dialog.texts.t("script.wordPick")
        nameFilters: [dialog.texts.t("script.wordFilter")]
        defaultSuffix: "docx"
        onAccepted: dialog.save(selectedFile.toString())
    }
}
