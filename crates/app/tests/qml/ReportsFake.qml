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
    // BOB speaks in the first and is silent in the last of four scenes; ANNA speaks in two.
    property var course: ({
        scenes: [1, 2, 3, 4].map(n => ({ id: "s" + n, number: String(n), heading: "INT. " + n,
                                          eighths: 8, length: "1" })),
        rows: [{ id: "bob", name: "BOB", pause: "2",
                 marks: [{ scene: 0, speaks: true }, { scene: 3, speaks: false }] },
               { id: "anna", name: "ANNA", pause: "1",
                 marks: [{ scene: 1, speaks: true }, { scene: 3, speaks: true }] }]
    })
    function figureCourse(order) {
        call("figureCourse", [order])
        return JSON.stringify({ course: course })
    }
    function exportCourse(order, format, path) { return call("exportCourse", [order, format, path]) }
    function dialogueFigures() { return JSON.stringify(figures) }
    function reportFile(report) { return "file:///work/" + report + ".pdf" }
    function exportReport(report, format, path) { return call("exportReport", [report, format, path]) }
    function exportDialogue(figure, format, path) { return call("exportDialogue", [figure, format, path]) }
}
