import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import Kante

// DB-70: asks how the screenplay is output as PDF, then where. With `treatment` (K-18) it is the
// treatment: only the paper is asked, the switches do not apply. The paper starts from the
// project's and is kept there by the export, as are changes to the head and foot (K-38); scene
// numbers are asked each time. Cancelling either step writes nothing. The folder of the last output, of any dialog, is
// the controller's to offer.
//
//   request() → Papier A4 | Letter, Szenennummern, Kopf-/Fußzeile, Fassungen, Umfang → file dialog
//             → controller.exportScript("a4", "shown", "on", "scenes", "12, 14", file)
// The scope (K-12) is the whole book, scenes or pages by their printed numbers, the sides of a
// character, or the pages changed since the last locked version; the controller says what is
// wrong with a list, and the dialog does not go on until nothing is.
//   treatment: request() → Papier → file dialog → controller.exportTreatment("a4", file)
FormDialog {
    id: dialog

    /// The papers offered, `{ id, label }` each: the sizes of the project view that the
    /// screenplay can be paged for.
    property var papers: []
    /// The project's paper for the screenplay, as an id; the dialog starts from it.
    property string projectPaper: ""
    /// The treatment instead of the screenplay: only the paper is asked.
    property bool treatment: false
    /// What is chosen.
    property string paper: "a4"
    property bool numbers: true
    /// Mark the revisions (DB-41); asked only while a version is locked, else never sent.
    property bool revisions: true
    /// How many versions are locked; the switch shows from one.
    property int versions: 0
    /// What is printed: `book`, `scenes`, `pages`, `sides`, `changed`; `selection` is the list
    /// of numbers or the character's name.
    property string scope: "book"
    property string selection: ""
    /// The characters with a reply, `{ name, replies }` each, read when sides are chosen.
    property var figures: []
    /// A typed list waits for a pause before it is checked: a check lays out the whole book.
    property bool typing: false
    readonly property int typingPause: 300
    /// Why the scope cannot be printed, empty if it can or is not checked yet.
    readonly property string partError: {
        if (!visible || treatment || scope === "book" || typing) {
            return ""
        }
        if (scope === "changed" && versions === 0) {
            return texts.t("error.noVersions")
        }
        if (scope === "sides" && figures.length === 0) {
            return texts.t("error.noReplies")
        }
        // A changed book is checked again; `sessionRevision` would count each step of playing.
        controller.editRevision
        return controller.printPartError(scope, selection, paper)
    }
    readonly property var scopes: ["book", "scenes", "pages", "sides", "changed"]

    title: texts.t(treatment ? "script.treatmentTitle" : "script.pdfTitle")
    acceptText: texts.t("export.next")
    acceptEnabled: partError === "" && !typing

    function stopTyping() {
        pause.stop()
        typing = false
    }

    function pickScope(index) {
        stopTyping()
        scope = scopes[index]
        selection = ""
        if (scope === "sides") {
            readFigures()
        }
    }

    // The figure chosen stays while the book has it, else the first is.
    function readFigures() {
        figures = JSON.parse(controller.sidesFigures())
        const at = Math.max(0, figures.findIndex(f => f.name === selection))
        selection = figures.length > 0 ? figures[at].name : ""
        // The box keeps its index when the list is the same as last time.
        figureBox.currentIndex = figures.length > 0 ? at : -1
    }

    function request() {
        if (projectPaper !== "") {
            paper = projectPaper
        }
        scope = "book"
        selection = ""
        stopTyping()
        if (!treatment) {
            pageLines.fill(controller.pageLinesJson())
        }
        open()
    }

    // The file dialog, offered the project's title.
    function pick() {
        files.title = texts.t(treatment ? "script.treatmentPick" : "script.pdfPick")
        files.nameFilters = [texts.t("script.pdfFilter")]
        files.defaultSuffix = "pdf"
        files.currentFile = suggestion()
        files.open()
    }

    function suggestion() {
        return controller.scriptFile("pdf")
    }

    // The file was chosen: writes.
    function save(url) {
        if (treatment) {
            return controller.exportTreatment(paper, url)
        }
        if (scope !== "sides" && pageLines.edited) {
            controller.setPageLines(pageLines.values())
        }
        return controller.exportScript(paper, numbers ? "shown" : "hidden",
            revisions && versions > 0 ? "on" : "off", scope, selection, url)
    }

    submit: function () {
        pick()
        return true
    }

    KanteSectionLabel { text: dialog.texts.t("script.paper") }
    KanteSegmented {
        objectName: "paper"
        model: dialog.papers.map(p => p.label)
        currentIndex: dialog.papers.findIndex(p => p.id === dialog.paper)
        onActivated: index => {
            dialog.paper = dialog.papers[index].id
            // The segment control assigns its index and so drops the binding; the next
            // opening would show the paper chosen last time, not the project's.
            currentIndex = Qt.binding(() => dialog.papers.findIndex(p => p.id === dialog.paper))
        }
    }
    KanteSwitch {
        objectName: "numbers"
        visible: !dialog.treatment
        text: dialog.texts.t("script.sceneNumbers")
        checked: dialog.numbers
        onToggled: dialog.numbers = checked
    }
    PageLinesForm {
        id: pageLines
        objectName: "pageLines"
        // Sides print neither these lines nor the revision marks.
        visible: !dialog.treatment && dialog.scope !== "sides"
        Layout.fillWidth: true
        texts: dialog.texts
    }
    KanteSwitch {
        objectName: "revisions"
        visible: !dialog.treatment && dialog.versions > 0 && dialog.scope !== "sides" && dialog.scope !== "changed"
        text: dialog.texts.t("script.revisions")
        checked: dialog.revisions
        onToggled: dialog.revisions = checked
    }

    KanteSectionLabel { visible: !dialog.treatment; text: dialog.texts.t("script.scope") }
    KanteSegmented {
        id: scopeBar
        objectName: "scope"
        visible: !dialog.treatment
        model: dialog.scopes.map(k => dialog.texts.t("script.scope" + k.charAt(0).toUpperCase() + k.slice(1)))
        onActivated: index => {
            dialog.pickScope(index)
            currentIndex = Qt.binding(() => dialog.scopes.indexOf(dialog.scope))
        }
        currentIndex: dialog.scopes.indexOf(dialog.scope)
    }
    KanteTextField {
        objectName: "selection"
        Layout.fillWidth: true
        visible: dialog.scope === "scenes" || dialog.scope === "pages"
        placeholderText: dialog.texts.t(dialog.scope === "scenes" ? "script.scenesHint" : "script.pagesHint")
        Accessible.name: placeholderText
        text: dialog.selection
        onTextEdited: {
            // Set first: the new list must not be checked at once.
            dialog.typing = true
            pause.restart()
            dialog.selection = text
        }
    }
    Connections {
        target: dialog.controller
        enabled: dialog.visible && dialog.scope === "sides"
        function onEditRevisionChanged() {
            dialog.readFigures()
        }
    }
    Timer {
        id: pause
        interval: dialog.typingPause
        onTriggered: dialog.typing = false
    }
    KanteComboBox {
        id: figureBox
        objectName: "figure"
        Layout.fillWidth: true
        visible: dialog.scope === "sides" && dialog.figures.length > 0
        Accessible.name: dialog.texts.t("script.figure")
        model: dialog.figures.map(f => f.name + " (" + f.replies + ")")
        onActivated: index => dialog.selection = dialog.figures[index].name
    }
    KanteCallout {
        objectName: "partError"
        Layout.fillWidth: true
        // An empty list is not told as an error before anything is typed.
        visible: dialog.partError !== "" && (dialog.selection !== "" || dialog.scope === "changed" || dialog.scope === "sides")
        kind: KanteCallout.Kind.Danger
        text: dialog.partError
    }

    readonly property var hostWindow: dialog.parent ? dialog.parent.Window.window : null

    AppFileDialog {
        id: files
        objectName: "files"
        parentWindow: dialog.hostWindow
        fileMode: FileDialog.SaveFile
        onAccepted: dialog.save(selectedFile.toString())
    }
}
