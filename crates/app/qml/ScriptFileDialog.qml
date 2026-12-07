import QtQuick
import QtQuick.Dialogs

// DB-72, K-07: the screenplay as a file of another program (Final Draft, Fade In). Asks for the
// file only; the status line says where it went and what the format has no place for.
// Cancelling writes nothing. The folder of the last output, of any dialog, is the controller's
// to offer.
//
//   request() → file dialog → controller[exportCall](file)
AppFileDialog {
    id: files

    required property var texts
    required property var controller
    /// The extension offered (`fdx`) and the catalogue keys of the dialog's title and filter.
    required property string suffix
    required property string pickKey
    required property string filterKey
    /// The name of the controller's call that writes the file (`exportScriptFdx`).
    required property string exportCall

    title: texts.t(pickKey)
    nameFilters: [texts.t(filterKey)]
    defaultSuffix: suffix
    fileMode: FileDialog.SaveFile

    // The file dialog, offered the project's title.
    function request() {
        currentFile = suggestion()
        open()
    }

    function suggestion() {
        return controller.scriptFile(suffix)
    }

    // The file was chosen: writes.
    function save(url) {
        return controller[exportCall](url)
    }

    onAccepted: save(selectedFile.toString())
}
