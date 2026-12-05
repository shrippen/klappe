import QtQuick
import QtQuick.Dialogs

// DB-72: the screenplay as a Final Draft file. Asks for the file only; the status line says
// where it went and what FDX has no place for. Cancelling writes nothing. The folder of the
// last output, of any dialog, is the controller's to offer.
//
//   request() → file dialog → controller.exportScriptFdx(file)
AppFileDialog {
    id: files

    required property var texts
    required property var controller

    title: texts.t("script.fdxPick")
    nameFilters: [texts.t("script.fdxFilter")]
    defaultSuffix: "fdx"
    fileMode: FileDialog.SaveFile

    // The file dialog, offered the project's title.
    function request() {
        currentFile = suggestion()
        open()
    }

    function suggestion() {
        return controller.scriptFile("fdx")
    }

    // The file was chosen: writes.
    function save(url) {
        return controller.exportScriptFdx(url)
    }

    onAccepted: save(selectedFile.toString())
}
