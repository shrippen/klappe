import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante

// DB-07 in the window: find and replace in the screenplay's text by the rules of `script/`, as
// the terminal does, "only dialogue of" included. A card floating over the top right of the
// text, so it takes no row from the layout switch. Ctrl+F opens it; Enter goes to the next
// hit, Shift+Enter back, Esc closes. The hits are found anew at each step and Ersetzen takes
// the marked hit, so typing between two steps never hits a stale one. A replacement is one
// step of the text's own undo history. "Only in" limits the hits to the lines of one kind
// (a heading, an action …) and "Hits as report" saves the hits shown as a file (K-81).
//
//  +--------------------------------------------+
//  | [Suchen: anna              ]  2 von 5  ^ v x |
//  | [Ersetzen durch: Eva       ] [Ersetzen] [Alle ersetzen] |
//  | Nur Dialog von [Alle Figuren v]  (o) Groß-/Kleinschreibung |
//  | Nur in [Alle Arten v]            [Treffer als Bericht …] |
//  +--------------------------------------------+
HitCard {
    id: bar

    required property var texts
    required property var controller
    /// Sends the text typed so far to the session (the report reads the session's text).
    required property var flush
    /// The text searched in (ScriptDoc).
    required property var doc
    /// Shows the stretch `from` to `to` of the text selected and in view.
    required property var showText
    /// Puts `text` in place of `from` to `to` as one undo step, no typing.
    required property var putText
    /// The hits of the last step: `[[start, end], …]`.
    property var hits: []
    /// The hit shown, -1 for none.
    property int current: -1
    readonly property string caseMode: caseSwitch.checked ? "match" : "ignore"
    /// The cue the dialogue is limited to, empty for everyone (the first choice).
    readonly property string speaker: speakerBox.currentIndex <= 0 ? "" : speakerBox.currentText
    /// The cue names of the text, most frequent first.
    property var speakers: []
    /// The formats a report can be saved as, as ids (also the extensions); read when asked.
    property var reportFormats: []
    /// The kinds of line to limit the search to, `{ name, key }` each; from the controller, so
    /// the list stands once, in the services.
    readonly property var kinds: JSON.parse(controller.searchKindList())
    /// The name of the kind the hits are limited to, empty for every kind (the first choice).
    readonly property string kind: kindBox.currentIndex <= 0 ? "" : kinds[kindBox.currentIndex - 1].name
    readonly property alias findField: findField
    readonly property alias replaceField: replaceField
    /// The bar closed: the text takes the keys again.
    signal closed()

    previousText: texts.t("search.previous")
    nextText: texts.t("search.next")
    closeText: texts.t("search.close")
    previousName: "previousHit"
    nextName: "nextHit"
    closeName: "closeSearch"
    onStepped: direction => direction > 0 ? next() : previous()
    onCloseRequested: close()

    /// The names of the text now; the choice stays when the cue is still there.
    function refreshSpeakers() {
        const chosen = speaker
        const names = JSON.parse(controller.scriptSpeakers(doc.read()))
        if (JSON.stringify(names) === JSON.stringify(speakers)) {
            return
        }
        speakers = names
        const at = speakers.findIndex(n => controller.sameFigureName(n, chosen))
        speakerBox.currentIndex = at + 1
    }

    function open() {
        visible = true
        refreshSpeakers()
        findField.selectAll()
        findField.forceActiveFocus()
    }

    function close() {
        visible = false
        closed()
    }

    function find() {
        refreshSpeakers()
        hits = findField.text === "" ? [] : JSON.parse(controller.findInScript(doc.read(), findField.text, caseMode, speaker, kind))
    }

    /// The first hit at or after `at`, wrapping to the first.
    function from(at) {
        find()
        show(nextFrom(hits.map(h => h[0]), at))
    }

    function next() {
        from(doc.selectionStart === doc.selectionEnd ? doc.cursor : doc.selectionStart + 1)
    }

    /// The last hit before the selection, wrapping to the last.
    function previous() {
        find()
        show(previousFrom(hits.map(h => h[0]), doc.selectionStart))
    }

    function show(index) {
        current = index
        if (index >= 0) {
            showText(hits[index][0], hits[index][1])
        }
    }

    /// The marked hit becomes the replacement and the next one is shown; without a marked hit
    /// (typing moved it off) only the next one is shown.
    function replaceOne() {
        find()
        const marked = hits.findIndex(h => h[0] === doc.selectionStart && h[1] === doc.selectionEnd)
        if (marked < 0) {
            next()
            return
        }
        const after = hits[marked][0] + replaceField.text.length
        put(controller.replaceInScript(doc.read(), findField.text, caseMode, speaker, kind, replaceField.text, marked))
        from(after)
    }

    function replaceAll() {
        put(controller.replaceInScript(doc.read(), findField.text, caseMode, speaker, kind, replaceField.text, -1))
        find()
        current = -1
    }

    /// Asks for the file the hits shown are saved in.
    function askReport() {
        const formats = JSON.parse(controller.projectJson).report_formats || []
        reportFormats = formats
        files.nameFilters = formats.map(f => texts.t("export.filter.report." + f))
        files.defaultSuffix = formats[0] || ""
        files.currentFile = controller.reportFile("treffer")
        files.open()
    }

    /// The format of the file: the extension typed, else the one of the filter chosen.
    function reportFormat(url, filterIndex) {
        const name = url.substring(url.lastIndexOf("/") + 1)
        const typed = name.substring(name.lastIndexOf(".") + 1).toLowerCase()
        if (name.includes(".") && reportFormats.includes(typed)) {
            return typed
        }
        return reportFormats[filterIndex] || reportFormats[0]
    }

    /// Writes the hits of the search as shown to `url`.
    function saveReport(url) {
        flush()
        return controller.exportHits(findField.text, caseMode, speaker, kind, reportFormat(url, files.selectedNameFilter.index), url)
    }

    function put(json) {
        if (json === "") {
            return
        }
        const change = JSON.parse(json)
        putText(change.from, change.to, change.text)
    }

    lead: [
        KanteTextField {
            id: findField
            objectName: "findField"
            Layout.fillWidth: true
            placeholderText: bar.texts.t("search.find")
            Accessible.name: bar.texts.t("search.find")
            onTextEdited: bar.from(bar.doc.selectionStart)
            Keys.onReturnPressed: event => (event.modifiers & Qt.ShiftModifier) ? bar.previous() : bar.next()
            Keys.onEnterPressed: event => (event.modifiers & Qt.ShiftModifier) ? bar.previous() : bar.next()
            Keys.onEscapePressed: bar.close()
        },
        QQC2.Label {
            objectName: "hitCount"
            text: bar.findField.text === "" ? ""
                : bar.hits.length === 0 ? bar.texts.t("search.none")
                : bar.current < 0 ? bar.texts.t("search.total", { total: bar.hits.length })
                : bar.texts.t("search.count", { current: bar.current + 1, total: bar.hits.length })
        }
    ]

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteTextField {
            id: replaceField
            objectName: "replaceField"
            Layout.fillWidth: true
            placeholderText: bar.texts.t("search.replace")
            Accessible.name: bar.texts.t("search.replace")
            Keys.onReturnPressed: bar.replaceOne()
            Keys.onEnterPressed: bar.replaceOne()
            Keys.onEscapePressed: bar.close()
        }
        KanteButton {
            objectName: "replaceOne"
            text: bar.texts.t("search.replaceOne")
            enabled: bar.current >= 0
            onClicked: bar.replaceOne()
        }
        KanteButton {
            objectName: "replaceAll"
            text: bar.texts.t("search.replaceAll")
            enabled: bar.hits.length > 0
            onClicked: bar.replaceAll()
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        QQC2.Label {
            text: bar.texts.t("search.speaker")
            color: KanteStyle.mutedTextColor
        }
        KanteSearchCombo {
            id: speakerBox
            objectName: "speakerBox"
            Layout.fillWidth: true
            model: [bar.texts.t("search.everyone")].concat(bar.speakers)
            Accessible.name: bar.texts.t("search.speaker")
            onActivated: bar.from(bar.doc.selectionStart)
            Keys.onEscapePressed: bar.close()
        }
        KanteSwitch {
            id: caseSwitch
            objectName: "caseSwitch"
            text: bar.texts.t("search.matchCase")
            onToggled: bar.from(bar.doc.selectionStart)
        }
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        QQC2.Label {
            text: bar.texts.t("search.kind")
            color: KanteStyle.mutedTextColor
        }
        KanteSearchCombo {
            id: kindBox
            objectName: "kindBox"
            Layout.fillWidth: true
            model: [bar.texts.t("search.allKinds")].concat(bar.kinds.map(k => bar.texts.t(k.key)))
            Accessible.name: bar.texts.t("search.kind")
            onActivated: bar.from(bar.doc.selectionStart)
            Keys.onEscapePressed: bar.close()
        }
        KanteButton {
            objectName: "hitsReport"
            text: bar.texts.t("search.asReport")
            enabled: bar.hits.length > 0
            onClicked: bar.askReport()
        }
    }

    AppFileDialog {
        id: files
        objectName: "reportFiles"
        parentWindow: bar.Window.window
        fileMode: FileDialog.SaveFile
        title: bar.texts.t("export.pick.report")
        onAccepted: bar.saveReport(selectedFile.toString())
    }
}
