import QtQuick
import QtQuick.Dialogs

// The file dialog of a report: one filter per format of `reportFormats`, and the format of the
// file chosen, from the extension typed or else the filter. Used by the export dialog and the
// search card's "Hits as report".
//
//   ask("Save report", file) → dialog → reportFormat(selectedFile) → "csv"
AppFileDialog {
    id: dialog

    required property var texts
    /// The files a report can be written as, as ids (also the extensions); from the project view.
    property var reportFormats: []

    fileMode: FileDialog.SaveFile

    /// Opens the dialog for a report, offered `file` (a URL).
    function ask(heading, file) {
        title = heading
        nameFilters = reportFormats.map(f => texts.t("export.filter.report." + f))
        defaultSuffix = reportFormats[0] || ""
        currentFile = file
        open()
    }

    /// The format of the file `url`: the extension typed, else the one of the filter chosen.
    function reportFormat(url) {
        const name = url.substring(url.lastIndexOf("/") + 1)
        const typed = name.substring(name.lastIndexOf(".") + 1).toLowerCase()
        if (name.includes(".") && reportFormats.includes(typed)) {
            return typed
        }
        return reportFormats[selectedNameFilter.index] || reportFormats[0]
    }
}
