import QtQuick
import "FormChoices.js" as FormChoices
import QtTest
import "../../qml"

// The ground of the ProjectDialog tests (tst_projectdialog.qml, tst_projectcharacters.qml,
// tst_projectchanges.qml): a controller that notes calls, the dialog to make and the steps to its forms.
TestCase {
    id: tc
    width: 1000
    height: 800
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property string choicesJson: FormChoices.json
        property string sceneId: "m4djbtj6"
        property bool accept: true
        property var calls: []
        // What a rename would change in the script text (`sceneChanges`, `characterChanges`).
        property var changes: []
        property string projectJson: fixture
        readonly property string fixture: JSON.stringify({
            scenes: [
                { id: "m4djbtj6", number: "12", ownNumber: "12", heading: "INT. SÄNGERSAAL – TAG", location: "saengersaal", locationName: "Sängersaal", ownLocation: false, place: "Sängersaal" },
                { id: "szene-013", number: "13", ownNumber: "13", heading: "EXT. HOF", location: "hof", locationName: "Burghof", ownLocation: true, place: "Burg" }
            ],
            places: [
                { id: "saal", name: "Sängersaal", group: "", derived_group: "Sängersaal", variants: ["SAAL"], location: "saengersaal", location_name: "Sängersaal", scenes: ["12"] },
                { id: "burg", name: "Burg", group: "", derived_group: "Burg", variants: [], location: "", location_name: "", scenes: ["13", "14"] }
            ],
            locations: [
                { id: "hof", name: "Burghof", width: 30, depth: 20.5, height: 3.2, scenes: 1 },
                { id: "saengersaal", name: "Sängersaal", width: 20, depth: 13, height: 2.6, scenes: 1 }
            ],
            numbering: "scene",
            papers: [{ id: "a4", label: "A4" }, { id: "a3", label: "A3" }, { id: "letter", label: "Letter" }],
            script_papers: ["a4", "letter"],
            script: { language: "de", words: "local", paper: "letter", contd_after_action: false, line_slack: "off", scene_numbering: "locked", first_scene: 1, scene_continued: "on", locked_pages: false },
            numberings: ["scene", "camera", "group"],
            characters: [
                { id: "elisabeth", name: "Elisabeth", short: "E", color: "purple", group: 0, size: null, aliases: [] },
                { id: "burgvogt", name: "Burgvogt", short: "B", color: "blue", group: 0, size: 2.4, aliases: [] },
                { id: "gaeste", name: "Gäste", short: "G", color: "green", group: 12, size: null, aliases: [] }
            ]
        })

        // Every call is noted; a refusal sets the message the way the controller does.
        function call(name, args) {
            calls.push([name].concat(args))
            if (!accept) {
                status = "Refused"
            }
            return accept
        }
        // The session's rules, as far as the tests need them.
        function sameFigureName(a, b) { return a.trim().toUpperCase() === b.trim().toUpperCase() }
        function samePlaceName(a, b) { return a.split(/\s+/).join(" ").toUpperCase() === b.split(/\s+/).join(" ").toUpperCase() }
        function clearStatus() { status = "" }
        function sceneChanges(id, n, h) { return JSON.stringify(changes) }
        function characterChanges(id, n, a) { return JSON.stringify(changes) }
        function selectScene(id) { return call("selectScene", [id]) }
        function addScene(n, h, l) { return call("addScene", [n, h, l]) }
        function editScene(id, n, h, l, sun) { return call("editScene", [id, n, h, l, sun]) }
        function removeScene(id) { return call("removeScene", [id]) }
        function addLocation(n, v, w, d, h, site) { return call("addLocation", [n, v, w, d, h, site]) }
        function editLocation(id, n, v, w, d, h, site) { return call("editLocation", [id, n, v, w, d, h, site]) }
        function removeLocation(id) { return call("removeLocation", [id]) }
        function removeLocationAsk(id) { return "Drehort Burghof löschen? 1 Szene verliert ihren Drehort. Rückgängig mit Strg+Z." }
        function addCharacter(n, s, c, g, z) { return call("addCharacter", [n, s, c, g, z]) }
        function editCharacter(id, n, s, c, g, z, a) { return call("editCharacter", [id, n, s, c, g, z, a]) }
        function removeCharacter(id) { return call("removeCharacter", [id]) }
        function formatCheckList() {
            return JSON.stringify(["lowercaseCharacter", "orphanParenthetical", "doubleBlank", "edgeSpace", "headingWithoutTime"]
                                  .map(k => ({ name: k.replace(/[A-Z]/g, c => "_" + c.toLowerCase()), key: k })))
        }
        function setNumbering(name) { return call("setNumbering", [name]) }
        function removeVfxPoint(id) { return call("removeVfxPoint", [id]) }
        function setScriptSetup(l, w, p, c, s, n, f, m) { return call("setScriptSetup", [l, w, p, c, s, n, f, m]) }
    }

    TestTexts { id: de; language: "de" }
    property alias fake: fake
    property alias de: de

    Component {
        id: dialogComponent
        ProjectDialog {
            controller: fake
            texts: de
        }
    }

    function init() {
        fake.status = ""
        fake.accept = true
        fake.calls = []
        fake.changes = []
        fake.projectJson = fake.fixture
    }

    function make() {
        const pd = createTemporaryObject(dialogComponent, tc)
        verify(pd)
        return pd
    }

    function opened(pd) {
        pd.open()
        const dialog = findChild(pd, "dialog")
        tryCompare(dialog, "opened", true)
        return dialog
    }

    // The tab `index` of the dialog `pd`: its list.
    function listOf(pd, name) {
        return findChild(pd, name)
    }

    function showTab(pd, index) {
        findChild(pd, "tabs").activated(index)
        wait(0)
    }

    // Button `name` of the form `form`.
    function press(form, name) {
        findChild(form, name).clicked()
    }

    // Selects the entry `id` of the list `list`, which shows its form.
    function select(pd, list, form, id) {
        listOf(pd, list).currentId = id
        const f = findChild(pd, form)
        verify(f.visible)
        return f
    }
}
