import QtQuick
import QtQuick.Dialogs

// K-07: the screenplay as a Fade In file. Asks for the file only; the status line says
// where it went and what Fade In has no place for. Cancelling writes nothing. The folder of the
// last output, of any dialog, is the controller's to offer.
//
//   request() → file dialog → controller.exportScriptFadein(file)
AppFileDialog {
    id: files

    required property var texts
    required property var controller

    title: texts.t("script.fadeInPick")
    nameFilters: [texts.t("script.fadeInFilter")]
    defaultSuffix: "fadein"
    fileMode: FileDialog.SaveFile

    // The file dialog, offered the project's title.
    function request() {
        currentFile = suggestion()
        open()
    }

    function suggestion() {
        return controller.scriptFile("fadein")
    }

    // The file was chosen: writes.
    function save(url) {
        return controller.exportScriptFadein(url)
    }

    onAccepted: save(selectedFile.toString())
}
