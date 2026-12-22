import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Window
import org.kde.kirigami as Kirigami
import Kante
import "MaterialData.js" as MaterialData

// D-68 (planung/DESIGN.md): the material module (the module bar). The files of a shoot as
// sources (a memory card, a folder), their recordings, and where each belongs. Stage 1: the
// inventory and the assignment.
//
//  ┌ Quellen ─────────┬ Aufnahmen ───────────────────┬ Aufnahme ────────┐
//  │ Karte A  [Neu …] │ 10:02 C0001.NEV Hauptshot  ? │ Dateien          │
//  │ [Quelle …]       │ 10:09 D0001.MP4 Ausschuss  ! │ Rolle, Zuordnung │
//  │ Alle · Drehtage  │                              │ Vorschläge       │
//  └──────────────────┴──────────────────────────────┴──────────────────┘
// A program that is missing (exiftool, ffprobe) is said in a note above. Reading a source runs
// on a thread of the bridge: the row shows it, the window stays alive.
ColumnLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the sources beside the table, and of the recording beside it.
    readonly property real sourcesWidth: Kirigami.Units.gridUnit * 16
    readonly property real recordingWidth: Kirigami.Units.gridUnit * 20
    readonly property var material: MaterialData.of(controller.materialJson)
    /// The filter chosen, and the recording the right column shows; "" for none.
    property string filterKey: "all"
    property string recordingId: ""
    readonly property var rows: MaterialData.rows(material, filterKey)
    readonly property var recording: rows.find(r => r.id === recordingId) || null

    // A source: its filters and recordings come, nothing is chosen in them yet.
    function pickSource(id) {
        filterKey = "all"
        recordingId = ""
        controller.materialShow(id)
    }

    function show() {
        controller.materialShow("")
    }

    onVisibleChanged: if (visible) show()
    Component.onCompleted: if (visible) show()

    spacing: 0

    KanteCallout {
        objectName: "materialNotice"
        visible: view.controller.materialNotice !== ""
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        kind: KanteCallout.Kind.Warn
        text: view.controller.materialNotice
    }

    // A copy to another folder (D-80): how far it is, and the way out.
    KanteCallout {
        objectName: "materialCopying"
        visible: view.controller.materialCopying !== ""
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        kind: KanteCallout.Kind.Info
        text: view.controller.materialCopying

        KanteButton {
            objectName: "materialCopyCancel"
            text: view.texts.t("material.copy.cancel")
            onClicked: view.controller.materialCopyCancel()
        }
    }

    // A card offload whose target folder is not there (a drive that is out): the way out.
    KanteCallout {
        objectName: "offloadWaiting"
        visible: view.controller.offloadWaiting !== ""
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        kind: KanteCallout.Kind.Info
        text: view.controller.offloadWaiting + "\n" + view.texts.t("material.offloadGiveUpHint")

        KanteButton {
            objectName: "offloadGiveUp"
            text: view.texts.t("material.offloadGiveUp")
            onClicked: view.controller.offloadGiveUp()
        }
    }

    // Nothing to show yet: say what a source is and offer to add one.
    KanteEmptyState {
        objectName: "materialEmpty"
        visible: view.material.sources.length === 0
        Layout.alignment: Qt.AlignHCenter
        Layout.topMargin: Kirigami.Units.gridUnit * 2
        Layout.maximumWidth: Kirigami.Units.gridUnit * 28
        Layout.fillWidth: true
        title: view.texts.t("module.material")
        text: view.texts.t("material.empty")

        KanteButton {
            objectName: "addFirstSource"
            text: view.texts.t("material.add")
            emphasis: KanteButton.Emphasis.Primary
            onClicked: folderDialog.open()
        }
    }

    RowLayout {
        visible: view.material.sources.length > 0
        Layout.fillWidth: true
        Layout.fillHeight: true
        spacing: 0

        MaterialSources {
            objectName: "materialSources"
            Layout.fillHeight: true
            Layout.preferredWidth: view.sourcesWidth
            Layout.maximumWidth: view.sourcesWidth
            Layout.margins: Kirigami.Units.smallSpacing
            texts: view.texts
            controller: view.controller
            busy: view.controller.materialBusy
            filterKey: view.filterKey
            onSourcePicked: id => view.pickSource(id)
            onRescanRequested: id => view.controller.materialRescan(id)
            onSortRequested: source => sortDialog.openFor(source)
            onSortUndoRequested: (id, shown) => view.controller.materialSortUndo(id, shown)
            onAddRequested: folderDialog.open()
            onFilterPicked: key => {
                view.filterKey = key
                view.recordingId = ""
            }
        }

        Kirigami.Separator { Layout.fillHeight: true }

        MaterialTable {
            objectName: "materialTable"
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: Kirigami.Units.smallSpacing
            texts: view.texts
            rows: view.rows
            currentId: view.recordingId
            onPicked: id => view.recordingId = id
        }

        Kirigami.Separator { Layout.fillHeight: true }

        ColumnLayout {
            Layout.fillHeight: true
            Layout.preferredWidth: view.recordingWidth
            Layout.maximumWidth: view.recordingWidth
            Layout.margins: Kirigami.Units.largeSpacing

            MaterialRecording {
                objectName: "materialRecording"
                visible: view.recording !== null
                Layout.fillWidth: true
                Layout.fillHeight: true
                texts: view.texts
                controller: view.controller
                recording: view.recording
                material: view.material
                busy: view.controller.materialBusy !== ""
            }

            KanteEmptyState {
                objectName: "materialPick"
                visible: view.recording === null
                Layout.fillWidth: true
                title: view.texts.t("material.pick")
            }
            Item { visible: view.recording === null; Layout.fillHeight: true }
        }
    }

    MaterialSort {
        id: sortDialog
        objectName: "sortDialog"
        texts: view.texts
        controller: view.controller
    }

    AppFolderDialog {
        id: folderDialog
        returnTo: view.Window.window
        title: view.texts.t("material.addTitle")
        onAccepted: view.controller.materialAdd(selectedFolder.toString())
    }
}
