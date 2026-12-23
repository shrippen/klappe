pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Dialogs
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// DB-70, D-81: the screenplay as PDF: every setting on the left, the page as it prints on the
// right; in a narrow window one of the two, by a toggle. Then where: a file, or a folder for
// several recipients. The choices stay while the window lives; paper and head and foot start
// from the project's and are kept there by the output. Cancelling writes nothing.
//
//   ┌ Papier · Umfang ──────┬──────────────┐
//   │ Schalter · Kopf/Fuß   │   page       │  every change → controller.previewScript(request)
//   │ Figuren · Empfänger   │ ‹ 3 von 98 › │
//   └───────────────────────┴──────────────┘
//   Weiter → file dialog   → controller.exportScript(request, file)
//          → folder dialog → controller.exportScriptFolder(request, folder, "keep")
//                            files there: ask → … "overwrite"
KanteDialog {
    id: dialog

    required property var texts
    required property var controller
    /// The papers offered, `{ id, label }` each: the sizes of the project view that the
    /// screenplay can be paged for.
    property var papers: []
    /// The project's paper for the screenplay, as an id; the dialog starts from it.
    property string projectPaper: ""
    /// How many versions are locked.
    property int versions: 0

    readonly property alias choices: chosen
    /// The characters with a reply, `{ name, replies }` each.
    property var figures: []
    /// The highlight colours, as `highlightColors` has them.
    property var colors: []
    /// Something typed waits for a pause: a preview lays out the whole book.
    property bool typing: false
    readonly property int typingPause: 300
    /// Counts the changes of head and foot: the form's draft tells none itself.
    property int lineEdits: 0
    /// Where the next preview starts.
    property int previewFrom: PrintPreview.From.Start
    /// Why the last preview could not be laid out.
    property string previewError: ""
    /// An output was refused: the dialog is back with the reason.
    property bool refused: false

    /// Below this width the settings and the preview take turns.
    readonly property int narrowBelow: Kirigami.Units.gridUnit * 38
    readonly property bool narrow: body.width < narrowBelow

    /// The request as it is now.
    readonly property string wanted: chosen.request(changedLines())
    /// Why nothing can be chosen yet to print, known without laying out; "" else.
    readonly property string missing: {
        if (chosen.scope === "sides" && figures.length === 0) {
            return texts.t("error.noReplies")
        }
        if (chosen.watermarked && chosen.names.length === 0) {
            return texts.t("error.noRecipients")
        }
        return ""
    }
    readonly property string partError: missing !== "" ? missing : previewError

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Large
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    title: texts.t("script.pdfTitle")
    acceptText: texts.t("export.next")
    rejectText: texts.t("form.cancel")
    acceptEnabled: partError === "" && !typing

    function changedLines() {
        if (lineEdits === 0 || !pageLines.edited || chosen.scope === "sides") {
            return null
        }
        return JSON.parse(pageLines.values())
    }

    function hold() {
        typing = true
        pause.restart()
    }

    function stopTyping() {
        pause.stop()
        typing = false
    }

    // A page's colour is told from the pages of every locked version (K-52).
    function stripReason(locked) {
        if (locked.length === 0) {
            return texts.t("script.stripNoVersion")
        }
        const open = locked.find(v => !v.hasPages)
        return open ? texts.t("error.noVersionPages", { name: open.name }) : ""
    }

    // What the book and the team have now; a choice of something gone is dropped.
    function readBook() {
        figures = JSON.parse(controller.sidesFigures())
        colors = JSON.parse(controller.highlightColors())
        chosen.stripBlocked = stripReason(JSON.parse(controller.versionsJson()).versions)
        const names = figures.map(f => f.name)
        chosen.highlight = chosen.highlight.filter(n => names.includes(n))
        if (chosen.scope === "sides" && !names.includes(chosen.selection)) {
            chosen.selection = names.length > 0 ? names[0] : ""
        }
        chosen.team = JSON.parse(controller.recipientList())
        chosen.ticked = chosen.ticked.filter(n => chosen.team.some(r => r.name === n))
    }

    // Once after all changes of one step.
    function preview() {
        Qt.callLater(dialog.layOut)
    }

    function layOut() {
        if (!visible || typing) {
            return
        }
        // Without a character there are no sides to ask for; a missing name hides no page.
        if (chosen.scope === "sides" && figures.length === 0) {
            page.stale = true
            previewError = ""
            return
        }
        previewError = page.refresh(wanted, previewFrom)
        previewFrom = PrintPreview.From.Shown
    }

    function request() {
        if (projectPaper !== "") {
            chosen.paper = projectPaper
        }
        stopTyping()
        pageLines.fill(controller.pageLinesJson())
        lineEdits = 0
        previewFrom = PrintPreview.From.Start
        page.clear()
        readBook()
        tabs.currentIndex = 0
        settings.scrollToTop()
        open()
    }

    // Where to: a folder for several recipients, else a file.
    function pick() {
        const target = JSON.parse(controller.printTarget(wanted))
        if (target.count > 1) {
            folders.currentFolder = target.url.substring(0, target.url.lastIndexOf("/"))
            folders.open()
            return
        }
        files.currentFile = target.url
        files.open()
    }

    function save(url) {
        if (!controller.exportScript(wanted, url)) {
            refuse()
        }
    }

    function saveFolder(url, existing) {
        const outcome = JSON.parse(controller.exportScriptFolder(wanted, url, existing))
        if (outcome.exist.length > 0) {
            overwrite.ask(url, outcome.exist)
            return
        }
        if (!outcome.done) {
            refuse()
        }
    }

    function refuse() {
        refused = true
        open()
    }

    onAboutToShow: {
        if (!refused) {
            controller.clearStatus()
        }
        refused = false
    }
    onAccepted: pick()
    onVisibleChanged: preview()
    onWantedChanged: preview()
    onTypingChanged: preview()

    PrintChoices {
        id: chosen
        onScopeChanged: dialog.previewFrom = PrintPreview.From.Start
        onSelectionChanged: dialog.previewFrom = PrintPreview.From.Start
    }
    Timer {
        id: pause
        interval: dialog.typingPause
        onTriggered: dialog.typing = false
    }
    // Another program may change the book while the dialog is open.
    Connections {
        target: dialog.controller
        enabled: dialog.visible
        function onEditRevisionChanged() {
            dialog.readBook()
            dialog.preview()
        }
    }

    Item {
        width: parent ? parent.width : implicitWidth
        height: parent ? parent.height : implicitHeight
        implicitWidth: dialog.narrowBelow
        // As high as the window lets it be; the settings scroll.
        implicitHeight: Kirigami.Units.gridUnit * 40

        ColumnLayout {
            id: body
            anchors.fill: parent
            spacing: Kirigami.Units.smallSpacing

            KanteCallout {
                objectName: "error"
                Layout.fillWidth: true
                Layout.minimumHeight: implicitHeight
                visible: text !== ""
                kind: KanteCallout.Kind.Danger
                text: dialog.controller.status
            }
            KanteCallout {
                objectName: "partError"
                Layout.fillWidth: true
                Layout.minimumHeight: implicitHeight
                // An empty list is not told as an error before anything is typed.
                visible: dialog.partError !== ""
                         && (dialog.choices.selection !== "" || (dialog.choices.scope !== "scenes" && dialog.choices.scope !== "pages"))
                kind: KanteCallout.Kind.Danger
                text: dialog.partError
            }
            KanteSegmented {
                id: tabs
                objectName: "tabs"
                visible: dialog.narrow
                model: [dialog.texts.t("script.settings"), dialog.texts.t("script.preview")]
                Accessible.role: Accessible.Grouping
                Accessible.name: dialog.texts.t("script.pdfView")
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: Kirigami.Units.largeSpacing

                KanteScrollArea {
                    id: settings
                    objectName: "settings"
                    visible: !dialog.narrow || tabs.currentIndex === 0
                    Layout.fillWidth: dialog.narrow
                    Layout.fillHeight: true
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 20

                    KanteFocusFollow {
                        flickable: settings.children[0] as Flickable
                    }

                    ColumnLayout {
                        width: parent.width
                        spacing: Kirigami.Units.smallSpacing

                        PaperChoice {
                            Layout.fillWidth: true
                            texts: dialog.texts
                            papers: dialog.papers
                            paper: chosen.paper
                            onPicked: paper => chosen.paper = paper
                        }
                        PrintScopeForm {
                            Layout.fillWidth: true
                            texts: dialog.texts
                            choices: chosen
                            figures: dialog.figures
                            onTyped: dialog.hold()
                        }
                        PrintSwitches {
                            Layout.fillWidth: true
                            texts: dialog.texts
                            choices: chosen
                            versions: dialog.versions
                        }
                        PageLinesForm {
                            id: pageLines
                            objectName: "pageLines"
                            // Sides keep their own head.
                            visible: chosen.scope !== "sides"
                            Layout.fillWidth: true
                            texts: dialog.texts
                            onChanged: {
                                dialog.hold()
                                dialog.lineEdits++
                            }
                        }
                        PrintHighlightForm {
                            Layout.fillWidth: true
                            texts: dialog.texts
                            choices: chosen
                            figures: dialog.figures
                            colors: dialog.colors
                        }
                        PrintRecipientForm {
                            Layout.fillWidth: true
                            texts: dialog.texts
                            choices: chosen
                            onTyped: dialog.hold()
                        }
                    }
                }
                PrintPreview {
                    id: page
                    objectName: "preview"
                    visible: !dialog.narrow || tabs.currentIndex === 1
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 20
                    controller: dialog.controller
                    texts: dialog.texts
                }
            }
        }
    }

    readonly property var hostWindow: dialog.parent ? dialog.parent.Window.window : null

    AppFileDialog {
        id: files
        objectName: "files"
        parentWindow: dialog.hostWindow
        fileMode: FileDialog.SaveFile
        title: dialog.texts.t("script.pdfPick")
        nameFilters: [dialog.texts.t("script.pdfFilter")]
        defaultSuffix: "pdf"
        onAccepted: dialog.save(selectedFile.toString())
    }
    AppFolderDialog {
        id: folders
        objectName: "folders"
        parentWindow: dialog.hostWindow
        title: dialog.texts.t("script.pdfFolderPick")
        onAccepted: dialog.saveFolder(selectedFolder.toString(), "keep")
    }
    KanteDialog {
        id: overwrite
        objectName: "overwrite"

        property string folder: ""
        property var found: []
        readonly property int listHeight: Kirigami.Units.gridUnit * 10

        function ask(url, names) {
            folder = url
            found = names
            open()
        }

        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        destructive: true
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        title: dialog.texts.t("script.overwriteTitle")
        acceptText: dialog.texts.t("script.overwrite")
        rejectText: dialog.texts.t("form.cancel")
        onAccepted: dialog.saveFolder(folder, "overwrite")
        // Back to the settings, nothing written.
        onRejected: dialog.open()

        // Many names scroll, so the buttons stay in the window.
        KanteScrollArea {
            id: foundList
            objectName: "overwriteList"
            width: parent ? parent.width : implicitWidth
            implicitHeight: Math.min(warning.implicitHeight, overwrite.listHeight)
            activeFocusOnTab: scrollable
            Accessible.name: overwrite.title

            KanteCallout {
                id: warning
                objectName: "overwriteText"
                width: parent.width
                kind: KanteCallout.Kind.Warn
                text: dialog.texts.t("script.overwriteText", { files: overwrite.found.join(", ") })
            }
        }
    }
}
