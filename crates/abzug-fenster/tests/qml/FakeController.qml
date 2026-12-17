import QtQuick

// The controller's surface as the page uses it (src/bridge.rs), with invented values, and a
// list of the calls it got.
QtObject {
    property string state: "idle"
    property string cardsJson: "[]"
    property string cardJson: "null"
    property string targetsJson: "[]"
    property string templateText: "{datum}/{karte}/{pfad}"
    property bool proxyFolder: false
    property string previewJson: JSON.stringify({example: "2026-12-06/A001/…", fault: null})
    property string projectJson: "null"
    property string gap: "gap.card"
    property string progressJson: ""
    property string outcomeJson: ""
    property string settingsNotice: ""
    property var calls: []

    function chooseCard(folder) { calls.push(["chooseCard", folder]) }
    function setCardName(name) { calls.push(["setCardName", name]) }
    function addTarget(folder) { calls.push(["addTarget", folder]) }
    function removeTarget(index) { calls.push(["removeTarget", index]) }
    function setTemplate(text) { calls.push(["setTemplate", text]) }
    function setProxies(sorted) { calls.push(["setProxies", sorted]) }
    function setProject(folder) { calls.push(["setProject", folder]) }
    function start() { calls.push(["start"]) }
    function again() { calls.push(["again"]) }
    function refresh() { calls.push(["refresh"]) }
}
