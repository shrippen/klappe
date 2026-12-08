import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// D-78: the reports module (the module bar). The reports of DB-61 as tables in the window:
// the list on the left, the table of the chosen one over the rest. The session works the
// cells out, the same code that fills the file (`controller.reportTables`); the window sets
// them. "Save as …" writes the report shown through the dialog of the menu "Ausgeben".
//
//  ┌ BERICHTE ──────────┬──────────────────────────────────────────┐
//  │ Szenen             │ Szenen                  [Speichern als …]│
//  │ Spielorte          │ Nummer  Kopf              Länge  Figuren │
//  │ Figuren je Szene   │ 14      INT. WACHRAUM …   1/8    ANNA    │
//  │ Revisionen (grau)  │                                          │
//  └────────────────────┴──────────────────────────────────────────┘
// A report that cannot be made now is greyed with its reason; one that fails (no scene in the
// book) is an empty surface with the session's words. The dialogue report asks for its
// character first. Stage 1 shows once per choice: sorting, filter and recalculation are D-78
// (3) and (4).
RowLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the list beside the table.
    readonly property real listWidth: Kirigami.Units.gridUnit * 14
    /// `controller.reportList()` parsed: `{ id, key }` in the order of the menu.
    readonly property var reports: JSON.parse(controller.reportList())
    /// The ids that can be made now.
    readonly property var ready: ProjectData.of(controller.projectJson).reports_ready || []
    /// The id of the report in view and, for the dialogue, the id of its character; "" for none.
    property string report: ""
    property string figure: ""
    /// What the session said: `{ tables }` or `{ error }`.
    property var shown: ({ tables: [], error: "" })
    readonly property var tables: shown.tables || []
    readonly property string error: shown.error || ""
    /// Nothing to set: no report chosen, or one that failed or has no row at all.
    readonly property bool bare: report === "" || error !== "" || tables.every(t => t.rows.length === 0)

    /// A report was clicked: the dialogue asks for its character first.
    function pick(id) {
        if (id === "dialog") {
            exportDialog.requestFigure()
            return
        }
        report = id
        figure = ""
        refresh()
    }

    // The session makes the tables again, from the book as it is now.
    function refresh() {
        if (report === "") {
            shown = ({ tables: [], error: "" })
            return
        }
        const text = controller.reportTables(report, figure)
        shown = text === "" ? ({ tables: [], error: "" }) : JSON.parse(text)
    }

    function nameOf(id) {
        const row = reports.find(r => r.id === id)
        return row ? texts.t(row.key) : ""
    }

    spacing: 0

    onVisibleChanged: if (visible) refresh()

    // Another project: the choice does not carry over.
    Connections {
        target: view.controller
        function onLoadedChanged() {
            view.report = ""
            view.figure = ""
            view.refresh()
        }
    }

    ColumnLayout {
        Layout.fillHeight: true
        Layout.preferredWidth: view.listWidth
        Layout.maximumWidth: view.listWidth
        Layout.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        KanteSectionLabel { text: view.texts.t("report.viewList"); rule: true; Layout.fillWidth: true }

        Repeater {
            model: view.reports

            KanteListRow {
                required property var modelData
                objectName: "report." + modelData.id
                Layout.fillWidth: true
                text: view.texts.t(modelData.key)
                enabled: view.ready.includes(modelData.id)
                disabledReason: view.texts.t("report.reason." + modelData.id)
                selected: modelData.id === view.report
                onClicked: view.pick(modelData.id)
            }
        }

        Item { Layout.fillHeight: true }
    }

    Kirigami.Separator { Layout.fillHeight: true }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            visible: view.report !== ""
            Layout.fillWidth: true

            KanteHeading {
                objectName: "reportName"
                Layout.fillWidth: true
                text: view.nameOf(view.report)
            }
            KanteButton {
                objectName: "saveAs"
                text: view.texts.t("report.viewSave")
                enabled: view.error === ""
                onClicked: exportDialog.requestReport(view.report, view.report === "dialog" ? view.figure : undefined)
            }
        }

        ReportTables {
            objectName: "reportTables"
            visible: !view.bare
            Layout.fillWidth: true
            Layout.fillHeight: true
            texts: view.texts
            tables: view.tables
        }

        // No report yet, a failure, or a report without a row: the surface says it (D-17).
        KanteEmptyState {
            objectName: "reportEmpty"
            visible: view.bare
            Layout.alignment: Qt.AlignHCenter
            Layout.topMargin: Kirigami.Units.gridUnit * 2
            Layout.maximumWidth: Kirigami.Units.gridUnit * 28
            Layout.fillWidth: true
            title: view.report === "" ? view.texts.t("report.viewPick") : view.nameOf(view.report)
            text: view.report === "" ? view.texts.t("report.viewPickText")
                : (view.error !== "" ? view.error : view.texts.t("report.viewNoRows"))
        }

        Item { visible: view.bare; Layout.fillHeight: true }
    }

    ExportDialog {
        id: exportDialog
        objectName: "reportDialog"
        texts: view.texts
        controller: view.controller
        reportFormats: ProjectData.of(view.controller.projectJson).report_formats || []
        onFigurePicked: id => {
            view.report = "dialog"
            view.figure = id
            view.refresh()
        }
    }
}
