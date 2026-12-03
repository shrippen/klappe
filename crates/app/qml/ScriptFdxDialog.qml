import QtQuick
import QtQuick.Dialogs

// DB-72: the screenplay as a Final Draft file. Asks for the file only; the status line says
// where it went and what FDX has no place for. Cancelling writes nothing. The folder is kept
// for the session.
//
//   request() → file dialog → controller.exportScriptFdx(file)
FileDialog {
    id: files

    required property var texts
    required property var controller
    /// The folder of the last output, as a `file://` URL; empty before the first one.
    property string lastFolder: ""

    title: texts.t("script.fdxPick")
    nameFilters: [texts.t("script.fdxFilter")]
    defaultSuffix: "fdx"
    fileMode: FileDialog.SaveFile

    // The file dialog, offered the project's title in the folder of the last output.
    function request() {
        currentFile = suggestion()
        open()
    }

    // `scriptFile` names the screenplay's PDF; the FDX takes the same name.
    function suggestion() {
        const url = controller.scriptFile().replace(/\.pdf$/, ".fdx")
        if (url === "" || lastFolder === "") {
            return url
        }
        return lastFolder + url.substring(url.lastIndexOf("/"))
    }

    // The file was chosen: remembers the folder and writes.
    function save(url) {
        lastFolder = url.substring(0, url.lastIndexOf("/"))
        return controller.exportScriptFdx(url)
    }

    // The file dialog is a window of its own; without a window manager nobody hands the keys
    // back when it closes, and the shortcuts stay dead (Q1-19).
    onVisibleChanged: {
        if (!visible && parentWindow) {
            parentWindow.requestActivate()
        }
    }
    onAccepted: save(selectedFile.toString())
}
