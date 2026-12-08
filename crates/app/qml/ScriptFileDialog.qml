import QtQuick
import QtQuick.Dialogs

// DB-72, K-07, K-09: the screenplay as a file of another program (Final Draft, Fade In, Open
// Screenplay). Asks for the file only; the status line says where it went and what the format
// has no place for. Cancelling writes nothing. The folder of the last output, of any dialog,
// is the controller's to offer.
//
//   request() → file dialog → controller.exportScriptFile(format.id, file)
AppFileDialog {
    id: files

    required property var texts
    required property var controller
    /// A row of the project view's `script_formats`: `{ id, extension }`. The catalogue keys
    /// of the dialog are `script.<id>Pick` and `script.<id>Filter`.
    required property var format

    title: texts.t("script." + format.id + "Pick")
    nameFilters: [texts.t("script." + format.id + "Filter")]
    defaultSuffix: format.extension
    fileMode: FileDialog.SaveFile

    // The file dialog, offered the project's title.
    function request() {
        currentFile = suggestion()
        open()
    }

    function suggestion() {
        return controller.scriptFile(format.extension)
    }

    // The file was chosen: writes.
    function save(url) {
        return controller.exportScriptFile(format.id, url)
    }

    onAccepted: save(selectedFile.toString())
}
