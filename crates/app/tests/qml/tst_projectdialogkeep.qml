import QtQuick
import QtTest
import "../../qml"

// ProjectDialog: a list keeps its scroll position and its selection when an edit comes back
// as a new project (the real controller sends the whole project again).
TestCase {
    id: tc
    name: "ProjectDialogKeep"
    width: 1280
    height: 720
    when: windowShown
    visible: true

    readonly property int many: 60
    readonly property int far: 50

    function pad(i) { return String(i).padStart(2, "0") }

    QtObject {
        id: fake
        property string status: ""
        property string sceneId: "s00"
        property int version: 0
        property var assigned: ({})
        property string projectJson: make()

        // The same project again, as after an edit.
        function make() {
            const ids = Array.from({ length: tc.many }, (_, i) => tc.pad(i))
            return JSON.stringify({
                scenes: ids.map(i => ({ id: "s" + i, number: String(Number(i) + 1), heading: "INT. ORT " + i + mark("s" + i), location: "l" + i,
                                        locationName: "Ort " + i, ownLocation: false, place: "P" + i })),
                places: ids.map(i => ({ id: "p" + i, name: "Spielort " + i, group: "", derived_group: "Spielort " + i, variants: [],
                                        location: assigned["p" + i] || "", location_name: assigned["p" + i] ? "Ort " + i : "", scenes: [] })),
                locations: ids.map(i => ({ id: "l" + i, name: "Ort " + i + mark("l" + i), width: 5, depth: 5, height: 2.6, scenes: 0, places: [] })),
                numbering: "scene",
                numberings: ["scene"],
                characters: ids.map(i => ({ id: "c" + i, name: "Figur " + i + mark("c" + i), short: "F", color: "red", group: 0, size: null, aliases: [] }))
            })
        }
        // An edited entry reads differently afterwards.
        function mark(id) { return assigned[id] ? " (edited)" : "" }
        function again() {
            version += 1
            projectJson = make().replace('"numbering":"scene"', '"numbering":"scene","v":' + version)
            return true
        }
        function clearStatus() { status = "" }
        function formatCheckList() { return "[]" }
        function removeLocationAsk(id) { return "" }
        function sameFigureName(a, b) { return a === b }
        function samePlaceName(a, b) { return a === b }
        function placeEditOk(id, name, variants) { return true }
        function sceneChanges(id, n, h) { return "[]" }
        function characterChanges(id, n, a) { return "[]" }
        function editScene(id, n, h, l, sun) { assigned[id] = "x"; return again() }
        // The place is shot at the location now: its row reads differently.
        function editPlace(id, n, v, l) {
            assigned[id] = l
            return again()
        }
        function editLocation(id, n, v, w, d, h, site) { assigned[id] = "x"; return again() }
        function editCharacter(id, n, s, c, g, z, a) { assigned[id] = "x"; return again() }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ProjectDialog {
            controller: fake
            texts: de
        }
    }

    // A call the fake lacks shows up as a TypeError only.
    function init() {
        failOnWarning(/TypeError/)
    }

    // Opens the tab `index`, scrolls its list to row `far` and selects it.
    function scrolled(index, list, id) {
        const pd = createTemporaryObject(dialogComponent, tc)
        verify(pd)
        pd.open()
        tryCompare(findChild(pd, "dialog"), "opened", true)
        findChild(pd, "tabs").activated(index)
        wait(0)
        const rows = findChild(findChild(pd, list), "rows")
        rows.positionViewAtIndex(tc.far, ListView.Beginning)
        findChild(pd, list).currentId = id
        verify(rows.contentY > 0)
        // The dialog takes the form's height once it is laid out; the position is read after.
        let height = -1
        tryVerify(() => {
            const same = rows.height === height
            height = rows.height
            return same
        })
        rows.positionViewAtIndex(tc.far, ListView.Beginning)
        return { pd: pd, rows: rows, list: findChild(pd, list), y: rows.contentY }
    }

    function check(kind, index, list, form, id, change) {
        const at = scrolled(index, list, id)
        const f = findChild(at.pd, form)
        verify(f.visible)
        if (change) {
            change(f)
        }
        findChild(f, "apply").clicked()
        wait(50)

        compare(at.list.currentId, id, kind + " keeps its selection")
        compare(at.rows.contentY, at.y, kind + " keeps its scroll position")
    }

    function test_places_keep_their_place_when_a_location_is_assigned() {
        check("places", 1, "placeList", "placeForm", "p" + tc.far, f => { findChild(f, "locationBox").currentIndex = 1 })
    }

    function test_scenes_keep_their_place_after_an_edit() {
        check("scenes", 0, "sceneList", "sceneForm", "s" + tc.far, null)
    }

    function test_locations_keep_their_place_after_an_edit() {
        check("locations", 2, "locationList", "locationForm", "l" + tc.far, null)
    }

    function test_characters_keep_their_place_after_an_edit() {
        check("characters", 3, "characterList", "characterForm", "c" + tc.far, null)
    }
}
