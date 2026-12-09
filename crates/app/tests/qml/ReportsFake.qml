import QtQuick

// The controller of the reports tests: what `reportTables` answers is set by the test.
QtObject {
    property bool loaded: true
    property string status: ""
    property real duration: 0
    property var calls: []
    property var figures: [{ id: "anna", name: "ANNA", replies: 3 }]
    property string scriptText: ""
    signal switched()
    signal projectOpened()
    // What `reportTables` answers for a report, by id; the session's words for a failure.
    property var answers: ({})
    property var rows: [
        { id: "szenen", key: "report.szenen" }, { id: "statistik", key: "report.statistik" },
        { id: "dialog", key: "report.dialog" }, { id: "auszug", key: "report.auszug" },
        { id: "revisionen", key: "report.revisionen" }
    ]
    property string folder: "/projekte/a"
    property string projectJson: JSON.stringify({
        folder: { path: folder },
        reports_ready: ["szenen", "statistik", "dialog", "auszug"],
        report_formats: ["pdf", "csv", "ods", "xlsx"]
    })

    function call(name, args) {
        calls.push([name].concat(args))
        return true
    }
    function clearStatus() {}
    function reportList() { return JSON.stringify(rows) }
    function reportTables(report, figure) {
        call("reportTables", [report, figure])
        return JSON.stringify(answers[report] || { error: "Keine Szenen im Buch" })
    }
    function dialogueFigures() { return JSON.stringify(figures) }
    function reportFile(report) { return "file:///work/" + report + ".pdf" }
    function exportReport(report, format, path) { return call("exportReport", [report, format, path]) }
    function exportDialogue(figure, format, path) { return call("exportDialogue", [figure, format, path]) }
}
