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
// character first. A click on a head sorts the table, the field over it filters the rows, a
// double click on a row with a scene asks for it (`sceneRequested`). While the module is in view
// the tables are made again a moment after the book or the project changed, once for a run of
// changes; sort, filter and place stay. Out of view nothing is made; coming back makes them once.
// The figures over the running time are drawn, not tabled (`FigureCourseChart`), in an order
// chosen over them.
RowLayout {
    id: view

    /// Whether a calculation starts a report of its own (the order of the file, no filter) or
    /// goes on with the one in view.
    enum NewReport {
        No,
        Yes
    }

    required property var texts
    required property var controller

    /// "Open screenplay" on the empty surface of a report that failed: the book is where to
    /// go on.
    signal screenplayRequested()

    /// "Open schedule" there for a report by shooting day that lacks one.
    signal scheduleRequested()

    /// A row of the table with a scene was opened: the book is to show the scene `id`.
    signal sceneRequested(string id)

    /// The width of the list beside the table.
    readonly property real listWidth: Kirigami.Units.gridUnit * 14
    /// `controller.reportList()` parsed: `{ id, key }` in the order of the menu.
    readonly property var reports: JSON.parse(controller.reportList())
    /// The ids that can be made now.
    readonly property var ready: ProjectData.of(controller.projectJson).reports_ready || []
    /// The id of the report in view and, for the dialogue, the id of its character; "" for none.
    property string report: ""
    property string figure: ""
    /// The pause after the last change before the tables are made again; a run of changes (the
    /// controller says `switched` twice for one scene chosen) is one calculation.
    readonly property int pauseMs: 300
    /// The ids of the orders of the figures over the running time (K-76), and the one chosen.
    readonly property var orders: ["auftritt", "szenen"]
    property string order: orders[0]
    readonly property bool drawn: report === "verlauf"
    /// The rows of the Day out of Days, each a report of its own (N-24); the list shows the
    /// first, the switch over the table chooses.
    readonly property var dayRows: ["dood", "dood-orte", "dood-elemente"]
    /// The report in view has a column per shooting day and the schedule has none.
    readonly property bool lacksDays: dayRows.concat(["komparsen"]).includes(report)
        && !ready.includes(report)
    /// What the session said: `{ tables }`, `{ course }` or `{ error }`.
    property var shown: ({ tables: [], error: "" })
    readonly property var tables: shown.tables || []
    readonly property string error: shown.error || ""
    /// Nothing to set: no report chosen, or one that failed or has no row at all.
    /// The extract has a section for each scene even without an element, as the PDF a page.
    readonly property bool bare: report === "" || error !== "" || (drawn ? courseEmpty
        : (report !== "auszug" && tables.every(t => t.rows.length === 0)))
    readonly property bool courseEmpty: !shown.course || shown.course.rows.length === 0
    /// What the session answered last, to leave the tables as they are when it is the same.
    property string answer: ""
    /// The controller is being asked: what it changes on the way (a layout of the book) is no
    /// new change.
    property bool asking: false

    /// A report was clicked: the dialogue asks for its character first.
    function pick(id) {
        if (id === "dialog") {
            exportDialog.requestFigure()
            return
        }
        report = id
        figure = ""
        refresh(ReportsView.NewReport.Yes)
    }

    // The session makes the tables again, from the book as it is now. A new report starts with
    // the order of the file and no filter.
    function refresh(fresh = ReportsView.NewReport.No) {
        pause.stop()
        if (fresh === ReportsView.NewReport.Yes) {
            tableView.reset()
            filterField.text = ""
        }
        if (report === "") {
            answer = ""
            shown = ({ tables: [], error: "" })
            return
        }
        // Nobody could be chosen (no reply in the book): that stays said, there is no character
        // to ask the session for.
        if (report === "dialog" && figure === "") {
            answer = ""
            shown = ({ tables: [], error: texts.t("error.noReplies") })
            return
        }

        asking = true
        const text = drawn ? controller.figureCourse(order) : controller.reportTables(report, figure)
        asking = false
        if (text === answer && fresh === ReportsView.NewReport.No) {
            return
        }
        answer = text
        shown = text === "" ? ({ tables: [], error: "" }) : JSON.parse(text)
    }

    function clear() {
        report = ""
        figure = ""
        refresh(ReportsView.NewReport.Yes)
    }

    // The book or the project changed: made again after a pause, if the module is in view.
    function changed() {
        if (visible && !asking) {
            pause.restart()
        }
    }

    function nameOf(id) {
        const row = reports.find(r => r.id === id)
        return row ? texts.t(row.key) : ""
    }

    spacing: 0

    onVisibleChanged: if (visible) refresh()

    Timer {
        id: pause
        interval: view.pauseMs
        onTriggered: if (view.visible) view.refresh()
    }

    // Another project (also from an open one, which `loaded` does not tell): the table of the
    // old one does not stay, nothing is saved from it. A folder renamed or moved is the same
    // project: `projectOpened` does not come for it.
    //
    // Another scene or plan, undo, a change of the text or of the project: the choice stays and
    // is made again if the module is in view.
    Connections {
        target: view.controller
        function onLoadedChanged() {
            view.clear()
        }
        function onProjectOpened() {
            view.clear()
        }
        function onSwitched() {
            view.changed()
        }
        function onProjectJsonChanged() {
            view.changed()
        }
        function onScriptTextChanged() {
            view.changed()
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
            model: view.reports.filter(r => view.dayRows.indexOf(r.id) <= 0)

            KanteListRow {
                required property var modelData
                objectName: "report." + modelData.id
                Layout.fillWidth: true
                text: view.texts.t(modelData.key)
                enabled: view.ready.includes(modelData.id)
                disabledReason: view.texts.t("report.reason." + modelData.id)
                selected: modelData.id === view.report
                    || (modelData.id === view.dayRows[0] && view.dayRows.includes(view.report))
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
                onClicked: exportDialog.requestReport(view.report, view.report === "dialog" ? view.figure
                    : (view.drawn ? view.order : undefined))
            }
        }

        Flow {
            visible: view.drawn && !view.bare
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                text: view.texts.t("report.courseOrder")
                height: orderBox.height
                verticalAlignment: Text.AlignVCenter
            }
            KanteSegmented {
                id: orderBox
                objectName: "courseOrder"
                Accessible.name: view.texts.t("report.courseOrder")
                model: view.orders.map(id => view.texts.t("report.order." + id))
                currentIndex: view.orders.indexOf(view.order)
                onActivated: index => {
                    view.order = view.orders[index]
                    view.refresh()
                }
            }
        }

        KanteSegmented {
            objectName: "dayRows"
            visible: view.dayRows.includes(view.report)
            model: [view.texts.t("report.doodCast"), view.texts.t("report.doodPlaces"),
                    view.texts.t("report.doodElements")]
            currentIndex: view.dayRows.indexOf(view.report)
            Accessible.name: view.texts.t("report.doodRows")
            onActivated: index => {
                view.pick(view.dayRows[index])
                // The control assigns its index and so drops the binding.
                currentIndex = Qt.binding(() => view.dayRows.indexOf(view.report))
            }
        }

        KanteTextField {
            id: filterField
            objectName: "reportFilter"
            visible: !view.bare
            Layout.fillWidth: true
            placeholderText: view.texts.t("report.viewFilter")
            Accessible.name: view.texts.t("report.viewFilter")
        }

        ReportTables {
            id: tableView
            objectName: "reportTables"
            visible: !view.bare && !view.drawn
            Layout.fillWidth: true
            Layout.fillHeight: true
            texts: view.texts
            tables: view.tables
            filter: filterField.text
            onSceneRequested: id => view.sceneRequested(id)
        }

        FigureCourseChart {
            objectName: "figureCourse"
            visible: !view.bare && view.drawn
            Layout.fillWidth: true
            Layout.fillHeight: true
            texts: view.texts
            course: view.drawn && view.shown.course ? view.shown.course : ({ scenes: [], rows: [] })
            filter: filterField.text
            onSceneRequested: id => view.sceneRequested(id)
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

            KanteButton {
                objectName: "openScreenplay"
                visible: view.error !== "" && !view.lacksDays
                text: view.texts.t("script.open")
                onClicked: view.screenplayRequested()
            }
            KanteButton {
                objectName: "openSchedule"
                visible: view.error !== "" && view.lacksDays
                text: view.texts.t("report.openSchedule")
                onClicked: view.scheduleRequested()
            }
        }

        Item { visible: view.bare; Layout.fillHeight: true }
    }

    ExportDialog {
        id: exportDialog
        objectName: "reportDialog"
        texts: view.texts
        controller: view.controller
        reportFormats: ProjectData.of(view.controller.projectJson).report_formats || []
        // The controller has said on the status line why there is nobody to choose; the surface
        // says it too (D-17).
        onFigureMissing: {
            view.report = "dialog"
            view.figure = ""
            view.refresh(ReportsView.NewReport.Yes)
        }
        onFigurePicked: id => {
            view.report = "dialog"
            view.figure = id
            view.refresh(ReportsView.NewReport.Yes)
        }
    }
}
