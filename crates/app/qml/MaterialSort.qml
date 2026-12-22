import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-68 (M4): sorting the files of a source into folders. The template above, below it every
// file with its new path, or why it stays. Nothing moves before "Move"; the services make the
// preview (`controller.materialSortPreview`), this dialog only shows it. Instead of moving in
// the source, everything can be copied into another folder, which then is the source (D-80).
//
//  ┌ EINSORTIEREN: KARTE A ──────────────────────────────┐
//  │ [In der Quelle|In einen anderen Ordner kopieren]    │
//  │ [Ordner wählen …] /media/platte/dreh   (copy only)  │
//  │ [Tag und Rolle ▾] [{tag}/{rolle}/{datei}          ] │
//  │ (o ) Kamera-Proxys in „Proxy“ …                      │
//  │ JETZT                 DANACH                        │
//  │ A001/C0001.NEV        DT01/Hauptshot/C0001.NEV      │
//  │ A001/C0007.NEV        bleibt liegen, es fehlt: Rolle│
//  │ 5 Datei(en) ziehen um · 1 Aufnahme(n) bleiben liegen│
//  │                          [Abbrechen] [Verschieben]  │
//  └─────────────────────────────────────────────────────┘
KanteDialog {
    id: dialog

    required property var texts
    required property var controller
    /// The source to sort: `{ id, name }` of `MaterialData`.
    property var source: null

    /// How long typing rests before the preview follows, in ms.
    readonly property int typingPause: 250
    readonly property string placeholders: "{tag} {datum} {szene} {shot} {take} {rolle} {kamera} {quelle} {pfad}"
    readonly property var nothing: ({
        template: "", proxyFolder: false, templates: [], fault: "", lines: [], moves: 0, plan: "",
        summary: "", notice: "", runs: [], files: 0, refusal: ""
    })
    /// The segments of where the files go.
    readonly property int inSource: 0
    readonly property int toFolder: 1
    readonly property bool copies: where.currentIndex === toFolder
    /// The folder of the copy as a file URL; empty until chosen.
    property string target: ""
    /// The preview as the services gave it last.
    property var preview: nothing
    /// The templates on offer; they stay while a template has no preview.
    property var templates: []
    /// The text field or the switch changed and the preview does not show it yet.
    property bool stale: false

    function openFor(source) {
        dialog.source = source
        controller.clearStatus()
        where.currentIndex = inSource
        target = ""
        // The project's own template and choice.
        if (!load("", false)) {
            return
        }
        templates = preview.templates
        folders.text = preview.template
        proxies.checked = preview.proxyFolder
        settled()
        open()
    }

    // Asks for the preview; false when it was refused (the status line says why).
    function load(template, proxyFolder) {
        const json = copies && target !== ""
            ? controller.materialCopyPreview(source.id, template, proxyFolder, target)
            : controller.materialSortPreview(source.id, template, proxyFolder)
        preview = json === "" ? nothing : JSON.parse(json)
        return json !== ""
    }

    function changed() {
        stale = true
        pause.restart()
    }

    function settled() {
        pause.stop()
        stale = false
    }

    function refresh() {
        settled()
        // An empty field is no request for the project's own template.
        if (folders.text.trim() === "") {
            preview = nothing
            return
        }
        load(folders.text, proxies.checked)
    }

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Large
    title: source === null ? "" : texts.t("material.sort.title").replace("{name}", source.name)
    standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
    acceptText: texts.t(copies ? "material.copy.go" : "material.sort.go")
    acceptEnabled: !stale && controller.materialBusy === "" && preview.fault === ""
        && (copies ? target !== "" && preview.refusal === "" && preview.files > 0 : preview.moves > 0)
    rejectText: texts.t("form.cancel")

    onAccepted: {
        if (copies) {
            controller.materialCopy(source.id, folders.text, proxies.checked, preview.plan, target)
            return
        }
        controller.materialSort(source.id, folders.text, proxies.checked, preview.plan)
    }

    AppFolderDialog {
        id: targetDialog
        returnTo: dialog.contentItem.Window.window
        title: dialog.texts.t("material.copy.chooseTitle")
        onAccepted: {
            dialog.target = selectedFolder.toString()
            dialog.refresh()
        }
    }

    Timer {
        id: pause
        interval: dialog.typingPause
        onTriggered: dialog.refresh()
    }

    ColumnLayout {
        width: parent ? parent.width : implicitWidth
        spacing: Kirigami.Units.smallSpacing

        KanteSegmented {
            id: where
            objectName: "sortWhere"
            Accessible.name: dialog.texts.t("material.copy.mode")
            model: [dialog.texts.t("material.copy.inSource"), dialog.texts.t("material.copy.toFolder")]
            onActivated: dialog.refresh()
        }
        RowLayout {
            Layout.fillWidth: true
            visible: dialog.copies
            spacing: Kirigami.Units.smallSpacing

            KanteButton {
                objectName: "sortChooseTarget"
                text: dialog.texts.t("material.copy.choose")
                onClicked: targetDialog.open()
            }
            QQC2.Label {
                objectName: "sortTarget"
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                color: dialog.target === "" ? KanteStyle.mutedTextColor : KanteStyle.textColor
                text: dialog.target === "" ? dialog.texts.t("material.copy.noTarget")
                    : decodeURIComponent(dialog.target.replace(/^file:\/\//, ""))
            }
        }
        KanteCallout {
            objectName: "sortRefusal"
            Layout.fillWidth: true
            visible: dialog.copies && dialog.preview.refusal !== ""
            kind: KanteCallout.Kind.Warn
            text: dialog.preview.refusal
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteComboBox {
                id: presets
                objectName: "sortPresets"
                readonly property int own: dialog.templates.length
                Accessible.name: dialog.texts.t("material.sort.presets")
                model: dialog.templates.map(t => t.label).concat(dialog.texts.t("material.sort.own"))
                // The entry whose template stands in the field, else "Own".
                function follow() {
                    const at = dialog.templates.findIndex(t => t.template === folders.text.trim())
                    currentIndex = at < 0 ? own : at
                }
                onModelChanged: Qt.callLater(follow)
                onActivated: index => {
                    if (index < own) {
                        folders.text = dialog.templates[index].template
                        dialog.refresh()
                    }
                }
            }
            KanteTextField {
                id: folders
                objectName: "sortFolders"
                Layout.fillWidth: true
                Layout.fillHeight: true
                invalid: dialog.preview.fault !== ""
                Accessible.name: dialog.texts.t("material.sort.template")
                onTextChanged: presets.follow()
                onTextEdited: dialog.changed()
            }
        }
        QQC2.Label {
            objectName: "sortHint"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: dialog.preview.fault === "" ? KanteStyle.mutedTextColor : KanteStyle.warningColor
            text: dialog.preview.fault !== "" ? dialog.preview.fault
                : dialog.texts.t("material.sort.placeholders").replace("{list}", dialog.placeholders)
        }
        KanteSwitch {
            id: proxies
            objectName: "sortProxies"
            Layout.fillWidth: true
            text: dialog.texts.t("material.sort.proxies")
            onToggled: dialog.refresh()
        }

        Repeater {
            model: dialog.preview.runs

            KanteCallout {
                required property var modelData
                objectName: "sortRun." + modelData.device
                Layout.fillWidth: true
                kind: modelData.silent ? KanteCallout.Kind.Warn : KanteCallout.Kind.Info
                text: modelData.text

                KanteButton {
                    objectName: "sortDropRun." + modelData.device
                    visible: modelData.silent
                    text: dialog.texts.t("material.sort.dropRun")
                    onClicked: {
                        dialog.controller.materialDropRun(modelData.device)
                        // Later: the new preview takes this button away.
                        Qt.callLater(dialog.refresh)
                    }
                }
            }
        }
        KanteCallout {
            objectName: "sortNotice"
            Layout.fillWidth: true
            visible: dialog.preview.notice !== ""
            kind: KanteCallout.Kind.Warn
            text: dialog.preview.notice
        }

        KanteTableHeader {
            id: head
            Layout.fillWidth: true
            columns: [
                { title: dialog.texts.t("material.sort.colFrom"), width: 0 },
                { title: dialog.texts.t("material.sort.colTo"), width: 0 }
            ]
        }
        KanteListView {
            id: list
            objectName: "sortLines"
            Layout.fillWidth: true
            // Less in a low window, so the buttons stay in view.
            implicitHeight: Math.min(Kirigami.Units.gridUnit * 16, dialog.parent ? dialog.parent.height * 0.35 : 0)
            clip: true
            model: dialog.preview.lines
            Accessible.role: Accessible.List
            Accessible.name: dialog.preview.summary

            delegate: Item {
                id: line
                required property var modelData
                readonly property bool stays: modelData.to === ""
                width: ListView.view.rowWidth
                height: KanteStyle.unit(26)
                Accessible.role: Accessible.ListItem
                Accessible.name: modelData.from + ", " + (stays ? modelData.why : modelData.to)

                QQC2.Label {
                    x: head.columnX(0)
                    width: head.columnWidth(0)
                    anchors.verticalCenter: parent.verticalCenter
                    elide: Text.ElideMiddle
                    color: line.stays ? KanteStyle.mutedTextColor : KanteStyle.textColor
                    text: line.modelData.from
                    Accessible.ignored: true
                }
                QQC2.Label {
                    x: head.columnX(1)
                    width: head.columnWidth(1) - (line.width < head.width ? head.width - line.width : 0)
                    anchors.verticalCenter: parent.verticalCenter
                    elide: Text.ElideMiddle
                    color: line.stays ? KanteStyle.mutedTextColor : KanteStyle.textColor
                    text: line.stays ? line.modelData.why : line.modelData.to
                    Accessible.ignored: true
                }
            }
        }
        QQC2.Label {
            objectName: "sortSummary"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            font.bold: true
            color: KanteStyle.textColor
            text: dialog.preview.summary
        }
        QQC2.Label {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: dialog.texts.t(dialog.copies ? "material.copy.stays" : "material.sort.relink")
        }
    }
}
