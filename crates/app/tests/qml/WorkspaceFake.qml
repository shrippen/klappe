import QtQuick

// The controller as the Workspace tests need it (tst_workspace.qml, tst_workspace_columns.qml).
QtObject {
    property bool loaded: true
    property string planJson: ""
    property string selectedKey: ""
    property int selectedCount: 0
    property bool extendSelection: false
    property bool lassoSelection: false
    property bool asksNote: false
    property string noteText: ""
    property bool measuring: false
    property int scalePoints: 0
    property int areaPoints: 0
    property bool snappingOn: true
    property string gridName: "m1"
    property string choicesJson: JSON.stringify({
        grid: [{ id: "cm50", step_m: 0.5 }, { id: "m1", step_m: 1 }],
        figure: [{ id: "elisabeth", name: "Elisabeth" }],
        object: [{ kind: "table", label: "", width_m: 1.6, depth_m: 0.9, shape: "rect", custom: false }],
        light: ["fresnel-650"],
        color: ["red", "orange", "yellow", "green", "cyan", "blue", "purple"],
        dash: ["solid", "dashed", "dotted"],
        fill: ["outline", "filled"],
        layer: ["set", "figures", "cameras", "lights", "notes"]
    })
    property string layersJson: ""
    property string projectJson: ""
    property string sceneId: ""
    property string scriptText: ""
    property string locksJson: ""
    property string scriptJson: JSON.stringify([
        { kind: "scene", text: "INNEN. BURGHOF – TAG", current: false, chips: [] },
        { kind: "action", text: "Elisabeth steigt die Treppe hinab.", current: true,
          chips: [{ text: "12.1", kind: "shot", target: "s12-1", index: 0, label: "", at_s: 0 }] },
        { kind: "character", text: "ELISABETH", current: false, chips: [] },
        { kind: "dialogue", text: "Wer hat die Tür offen gelassen?", current: false, chips: [] }
    ])
    property string tracksJson: JSON.stringify([
        { kind: "cut", id: "cut", name: "Cut", label: "", shown: true, markers: [],
          segments: [{ from_s: 0, to_s: 12, text: "12.1", selected: true, key: "s12-1" },
                     { from_s: 12, to_s: 20, text: "12.2", selected: false, key: "s12-2" }] },
        { kind: "camera", id: "a", name: "A", label: "", shown: true, markers: [], segments: [] },
        { kind: "figure", id: "elisabeth", name: "Elisabeth", label: "red", shown: true, markers: [], segments: [] }
    ])
    property real time: 6
    property real duration: 20
    property var calls: []
    signal switched()
    // The controller says every pick of a shot (D-71); the shot panel then shows its fields.
    signal shotPicked(string id)
    signal looped(real toS)

    function markInfo() { return "{}" }
    function setTool() { return true }
    function clearSelection() {}
    function setDrawStyle() { return true }
    function setSnapping(on) { calls.push(["snap", on]) }
    function addPlan(name) { calls.push(["addPlan", name]); return true }
    function shootSceneAt(id) { calls.push(["shootAt", id]); return true }
    function setLengths(on) { calls.push(["lengths", on]) }
    function setGrid(name) { calls.push(["grid", name]) }
    function selectShot(id) { calls.push(["shot", id]) }
    function showLink(kind, target, index) { calls.push(["link", kind, target, index]); return true }
    function seek(at) { calls.push(["seek", at]) }
    function advance() { return false }
    function stepMark() {}
    function setTrack() {}
    function setLayer() {}
    function setLock() {}
    function editShot() { return true }
    function setupChoices() { return "[]" }
    function setFollow() { return true }
    function canAddShot() { return true }
    function addShotNamed(shortName, description) { return true }
    function copyShot() { return true }
    function deleteShot() { return true }
}
