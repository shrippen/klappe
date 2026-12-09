import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante

// LH-80, LH-81, LH-83: asks where an export goes. A plan export (PDF, PNG, SVG, frames) asks
// for the paper (size and orientation) first, then for the file or folder; the shot list asks
// for the file only. Cancelling either writes nothing. The paper starts from the project's and
// is kept there by the export; the folder of the last output, of any dialog, is the controller's
// to offer.
//
//   request("pdf") → paper A4 | A3 | Letter, Hoch | Quer → file dialog
//                  → controller.exportTo("pdf", order, "a4-portrait", file)
//
// A report (DB-61) asks for the file only; the file's extension or the chosen filter sets the
// format:  requestReport("szenen") → file dialog → controller.exportReport("szenen", "csv", file)
// The dialogue of one character (DB-52) asks for the character first:
//   requestReport("dialog") → character → file dialog → controller.exportDialogue(id, "csv", file)
// The report view (D-78) takes the dialogue's character without a file, and saves what it shows:
//   requestFigure() → character → signal figurePicked(id)
//   requestReport("dialog", "bob") → file dialog → controller.exportDialogue("bob", "csv", file)
// The video (LH-84) asks for frame rate, size and time range first; the choices stay for the
// session:
//   request("mp4") → 24 … 60 fps, 1280 × 720 …, whole plan | selected shot | from–to
//                  → file dialog → controller.exportVideo(25, "1080p", "span", shot, 2, 8, file)
FormDialog {
    id: dialog

    /// The order of the exported shot list: "cut" or "shooting".
    property string order: "cut"
    /// The sizes offered, `{ id, label }` each, the orientations, as ids, and the formats,
    /// `{ id, paper, extension }` each (`paper`: asks for a sheet; `extension`: of the file,
    /// null for a folder); from the project view, so the lists stand once, in the services.
    property var papers: []
    property var orientations: []
    property var formats: []
    /// The project's sheet, as ids; the dialog starts from it.
    property string projectSize: ""
    property string projectOrientation: ""
    /// What is chosen: a size id and an orientation id.
    property string size: "a4"
    property string orientation: "landscape"
    /// Size and orientation as the controller takes them: "a4-portrait".
    readonly property string paper: size + "-" + orientation
    /// The id of the format being asked for, one of `formats`.
    property string kind: ""
    readonly property var format: formats.find(f => f.id === kind)
    /// The files a report can be written as, as ids (also the extensions); from the project view.
    property var reportFormats: []
    /// The report being asked for, as `szenen`; empty while a plan export is.
    property string report: ""
    /// The characters the dialogue report offers, `{ id, name, replies }` each, most replies
    /// first, and the id of the one chosen.
    property var figures: []
    property string figure: ""
    readonly property bool asksFigure: report === "dialog"
    /// The character is chosen for the report view and no file follows.
    property bool figureOnly: false
    /// What a video offers and starts from, `{ rates, sizes, ranges, fps, size, range }`
    /// (rates in frames per second, sizes `{ id, label }` each, ranges as `whole`); from the
    /// project view.
    property var video: ({})
    readonly property var videoRates: video.rates || []
    readonly property var videoSizes: video.sizes || []
    readonly property var ranges: video.ranges || []
    /// What is chosen for the video: frames per second (0 before the first video), a size id,
    /// the kind of range (`whole`, `shot`, `span`) and, for `span`, its first and last second.
    property int fps: 0
    property string videoSize: ""
    property string range: ""
    property real fromS: 0
    property real toS: 0
    readonly property bool asksVideo: report === "" && format !== undefined && format.video === true
    readonly property bool asksPaper: !asksFigure && !asksVideo
    /// The length of the plan, the end of a `span`.
    readonly property real durationS: controller.duration || 0
    /// The selected shot as the shot list has it (`{ id, number, from_s, to_s }`); null for none.
    property var shot: null
    /// A video has a stretch to show: a shot to take it from, or from before to.
    readonly property bool rangeReady: range === "whole" || (range === "shot" ? shot !== null : toS > fromS)

    title: asksFigure ? texts.t("report.pickFigure") : (asksVideo ? texts.t("export.videoTitle") : texts.t("export.paperTitle"))
    acceptText: texts.t("export.next")
    acceptEnabled: !asksVideo || rangeReady

    /// The character of the dialogue report was chosen for the report view (`requestFigure`).
    signal figurePicked(string id)
    /// `requestFigure` found nobody to choose (no reply in the book).
    signal figureMissing()

    /// Asks for the file of the report `name`; `chosen` is the character of the dialogue
    /// report where it is known, which is then not asked for again.
    function requestReport(name, chosen) {
        dialog.report = name
        dialog.figureOnly = false
        if (!asksFigure) {
            pick()
            return
        }
        if (chosen !== undefined) {
            figure = chosen
            pick()
            return
        }
        askFigure()
    }

    /// Asks for the character of the dialogue report and says it in `figurePicked`; no file.
    function requestFigure() {
        dialog.report = "dialog"
        dialog.figureOnly = true
        askFigure()
    }

    function askFigure() {
        figures = JSON.parse(controller.dialogueFigures())
        // The controller has said why there is nobody to choose.
        if (figures.length === 0) {
            if (figureOnly) {
                figureMissing()
            }
            return
        }
        figure = figures[0].id
        open()
    }

    function request(kind) {
        dialog.report = ""
        dialog.figureOnly = false
        dialog.kind = kind
        if (asksVideo) {
            requestVideo()
            return
        }
        if (!format || !format.paper) {
            pick()
            return
        }
        if (projectSize !== "" && projectOrientation !== "") {
            size = projectSize
            orientation = projectOrientation
        }
        open()
    }

    // The first video starts from the project view's choices, a later one from the last
    // video's; a shot no longer selected falls back to the start's range, and a stretch that
    // no longer fits the plan to all of it.
    function requestVideo() {
        if (fps === 0) {
            fps = video.fps || 0
            videoSize = video.size || ""
            range = video.range || ""
        }
        if (range === "shot" && shot === null) {
            range = video.range || ""
        }
        if (toS <= fromS || toS > durationS) {
            fromS = 0
            toS = durationS
        }
        open()
    }

    // The file dialog, offered the plan's name.
    function pick() {
        if (report !== "") {
            files.title = texts.t("export.pick.report")
            files.nameFilters = reportFormats.map(f => texts.t("export.filter.report." + f))
            files.defaultSuffix = reportFormats[0] || ""
            files.currentFile = suggestion()
            files.open()
            return
        }
        if (format && format.extension === null) {
            folders.title = texts.t("export.pick." + kind)
            folders.currentFolder = suggestion().replace(/\/[^/]*$/, "")
            folders.open()
            return
        }
        files.title = texts.t("export.pick." + kind)
        files.nameFilters = [texts.t("export.filter." + kind)]
        files.defaultSuffix = format ? format.extension : ""
        files.currentFile = suggestion()
        files.open()
    }

    function suggestion() {
        return report !== "" ? controller.reportFile(report) : controller.exportFile(kind)
    }

    // The format of a report file: the extension typed, else the one of the filter chosen.
    function reportFormat(url, filterIndex) {
        const name = url.substring(url.lastIndexOf("/") + 1)
        const typed = name.substring(name.lastIndexOf(".") + 1).toLowerCase()
        if (name.includes(".") && reportFormats.includes(typed)) {
            return typed
        }
        return reportFormats[filterIndex] || reportFormats[0]
    }

    // The file was chosen: writes.
    function save(url) {
        if (asksFigure) {
            return controller.exportDialogue(figure, reportFormat(url, files.selectedNameFilter.index), url)
        }
        if (report !== "") {
            return controller.exportReport(report, reportFormat(url, files.selectedNameFilter.index), url)
        }
        if (asksVideo) {
            return controller.exportVideo(fps, videoSize, range, shot ? shot.id : "", fromS, toS, url)
        }
        return controller.exportTo(kind, order, paper, url)
    }

    // Tenths of a second, as the fields of the stretch count; typed with the language's comma.
    function tenths(seconds) {
        return Math.round(seconds * 10)
    }
    function tenthsText(value) {
        return texts.num(value / 10, 1)
    }
    function tenthsFrom(text) {
        return tenths(Number(text.replace(texts.t("unit.decimal"), ".")) || 0)
    }

    submit: function () {
        if (figureOnly) {
            figurePicked(figure)
            return true
        }
        pick()
        return true
    }

    KanteSectionLabel { visible: dialog.asksFigure; text: dialog.texts.t("report.figure") }
    KanteSearchCombo {
        id: figureBox
        objectName: "figureBox"
        Layout.fillWidth: true
        visible: dialog.asksFigure
        model: dialog.figures.map(f => f.name + " (" + f.replies + ")")
        Accessible.name: dialog.texts.t("report.figure")
        onActivated: index => dialog.figure = dialog.figures[index].id
    }
    // A pick sets the index itself, which ends the binding; Binding keeps it.
    Binding {
        target: figureBox
        property: "currentIndex"
        value: dialog.figures.findIndex(f => f.id === dialog.figure)
    }

    KanteSectionLabel { visible: dialog.asksPaper; text: dialog.texts.t("export.paper") }
    KanteSegmented {
        objectName: "paper"
        visible: dialog.asksPaper
        model: dialog.papers.map(p => p.label)
        currentIndex: dialog.papers.findIndex(p => p.id === dialog.size)
        onActivated: index => {
            dialog.size = dialog.papers[index].id
            // The segment control assigns its index and so drops the binding; request()
            // would set the project's paper and the display would not follow.
            currentIndex = Qt.binding(() => dialog.papers.findIndex(p => p.id === dialog.size))
        }
    }
    KanteSectionLabel { visible: dialog.asksPaper; text: dialog.texts.t("export.orientation") }
    KanteSegmented {
        objectName: "orientation"
        visible: dialog.asksPaper
        model: dialog.orientations.map(o => dialog.texts.t("export." + o))
        currentIndex: dialog.orientations.indexOf(dialog.orientation)
        onActivated: index => {
            dialog.orientation = dialog.orientations[index]
            // As with the paper: keeps the index following the chosen orientation.
            currentIndex = Qt.binding(() => dialog.orientations.indexOf(dialog.orientation))
        }
    }

    // LH-84: frame rate, size and the stretch of the plan the video shows.
    KanteSectionLabel { visible: dialog.asksVideo; text: dialog.texts.t("export.fps") }
    KanteSegmented {
        objectName: "fps"
        visible: dialog.asksVideo
        model: dialog.videoRates.map(r => String(r))
        currentIndex: dialog.videoRates.indexOf(dialog.fps)
        Accessible.name: dialog.texts.t("export.fps")
        onActivated: index => {
            dialog.fps = dialog.videoRates[index]
            // As with the paper: keeps the index following the chosen rate.
            currentIndex = Qt.binding(() => dialog.videoRates.indexOf(dialog.fps))
        }
    }
    KanteSectionLabel { visible: dialog.asksVideo; text: dialog.texts.t("export.videoSize") }
    KanteSegmented {
        objectName: "videoSize"
        visible: dialog.asksVideo
        model: dialog.videoSizes.map(s => s.label)
        currentIndex: dialog.videoSizes.findIndex(s => s.id === dialog.videoSize)
        Accessible.name: dialog.texts.t("export.videoSize")
        onActivated: index => {
            dialog.videoSize = dialog.videoSizes[index].id
            currentIndex = Qt.binding(() => dialog.videoSizes.findIndex(s => s.id === dialog.videoSize))
        }
    }
    KanteSectionLabel { visible: dialog.asksVideo; text: dialog.texts.t("export.range") }
    KanteSegmented {
        objectName: "range"
        visible: dialog.asksVideo
        model: dialog.ranges.map(r => dialog.texts.t("export.range." + r))
        // Without a selected shot it cannot be chosen; its hint says why.
        disabledIndexes: dialog.shot === null ? [dialog.ranges.indexOf("shot")] : []
        tooltips: dialog.ranges.map(r => r === "shot" && dialog.shot === null ? dialog.texts.t("export.range.noShot") : "")
        currentIndex: dialog.ranges.indexOf(dialog.range)
        Accessible.name: dialog.texts.t("export.range")
        onActivated: index => {
            dialog.range = dialog.ranges[index]
            currentIndex = Qt.binding(() => dialog.ranges.indexOf(dialog.range))
        }
    }
    QQC2.Label {
        objectName: "shotTimes"
        Layout.fillWidth: true
        visible: dialog.asksVideo && dialog.range === "shot" && dialog.shot !== null
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
        text: dialog.shot === null ? "" : dialog.texts.t("export.range.shotTimes", {
            number: dialog.shot.number,
            from: dialog.texts.num(dialog.shot.from_s, 1),
            to: dialog.texts.num(dialog.shot.to_s, 1)
        })
    }
    GridLayout {
        visible: dialog.asksVideo && dialog.range === "span"
        Layout.fillWidth: true
        columns: 2

        KanteSectionLabel { text: dialog.texts.t("field.from") }
        KanteSectionLabel { text: dialog.texts.t("field.to") }
        KanteSpinBox {
            objectName: "fromField"
            Layout.fillWidth: true
            editable: true
            from: 0
            to: dialog.tenths(dialog.durationS)
            value: dialog.tenths(dialog.fromS)
            invalid: !dialog.rangeReady
            textFromValue: (value, locale) => dialog.tenthsText(value)
            valueFromText: (text, locale) => dialog.tenthsFrom(text)
            Accessible.name: dialog.texts.t("field.from")
            onValueModified: {
                dialog.fromS = value / 10
                value = Qt.binding(() => dialog.tenths(dialog.fromS))
            }
        }
        KanteSpinBox {
            objectName: "toField"
            Layout.fillWidth: true
            editable: true
            from: 0
            to: dialog.tenths(dialog.durationS)
            value: dialog.tenths(dialog.toS)
            invalid: !dialog.rangeReady
            textFromValue: (value, locale) => dialog.tenthsText(value)
            valueFromText: (text, locale) => dialog.tenthsFrom(text)
            Accessible.name: dialog.texts.t("field.to")
            onValueModified: {
                dialog.toS = value / 10
                value = Qt.binding(() => dialog.tenths(dialog.toS))
            }
        }
    }

    // The file dialogs sit in this popup, which has no window while closed; the shot list
    // opens one without the paper form, so they take the window from the popup's parent.
    readonly property var hostWindow: dialog.parent ? dialog.parent.Window.window : null

    // The frames go into a new folder in the chosen one, named as the suggestion.
    AppFolderDialog {
        id: folders
        objectName: "folders"
        parentWindow: dialog.hostWindow
        onAccepted: dialog.save(selectedFolder.toString() + suggestion().substring(suggestion().lastIndexOf("/")))
    }

    AppFileDialog {
        id: files
        objectName: "files"
        parentWindow: dialog.hostWindow
        fileMode: FileDialog.SaveFile
        onAccepted: dialog.save(selectedFile.toString())
    }
}
