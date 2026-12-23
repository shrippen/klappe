import QtQuick
import "FormChoices.js" as FormChoices
import QtTest
import "../../qml"

// The scripted locations in the project dialog (D-21): the list with its shooting location, the
// form with the spellings as chips and the location, and a scene that follows its scripted
// location or has a location of its own.
TestCase {
    id: tc
    name: "Places"
    width: 1000
    height: 800
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property string choicesJson: FormChoices.json
        property string sceneId: "s12"
        property bool accept: true
        property var calls: []
        readonly property string fixture: JSON.stringify({
            scenes: [
                { id: "s12", number: "12", ownNumber: "12", heading: "INT. SAAL – TAG", location: "saal", locationName: "Sängersaal", ownLocation: false, place: "Sängersaal" },
                { id: "s13", number: "13", ownNumber: "13", heading: "EXT. BURG – TAG", location: "", locationName: "", ownLocation: false, place: "Burg" },
                { id: "s14", number: "14", ownNumber: "14", heading: "INT. BURG – NACHT", location: "hof", locationName: "Burghof", ownLocation: true, place: "Burg" },
                { id: "s15", number: "15", ownNumber: "15", heading: "INT. RAUM – TAG", location: "", locationName: "", ownLocation: false, place: "" }
            ],
            places: [
                { id: "saal-ort", name: "Sängersaal", group: "", derived_group: "Sängersaal", variants: ["SAAL"], location: "saal", location_name: "Sängersaal", scenes: ["12"], headings: 2 },
                { id: "burg-ort", name: "Burg", group: "", derived_group: "Burg", variants: [], location: "", location_name: "", scenes: ["13", "14"], headings: 0 }
            ],
            locations: [
                { id: "hof", name: "Burghof", width: 30, depth: 20, height: 3, scenes: 1 },
                { id: "saal", name: "Sängersaal", width: 20, depth: 13, height: 2.6, scenes: 1 }
            ],
            numbering: "scene",
            numberings: ["scene"],
            characters: []
        })
        property string projectJson: fixture

        function call(name, args) {
            calls.push([name].concat(args))
            if (!accept) {
                status = "Refused"
            }
            return accept
        }
        function samePlaceName(a, b) { return a.split(/\s+/).join(" ").toUpperCase() === b.split(/\s+/).join(" ").toUpperCase() }
        function clearStatus() { status = "" }
        function formatCheckList() { return "[]" }
        // Another program adds a location right before the dialog's own.
        property bool outside: false
        function sceneChanges(id, n, h) { return "[]" }
        function addScene(n, h, l) { return call("addScene", [n, h, l]) }
        function editScene(id, n, h, l, sun) { return call("editScene", [id, l]) }
        function editPlace(id, n, v, l, g) { return call("editPlace", [id, n, v, l, g]) }
        function editPlaceInBook(id, n, l, g) { return call("editPlaceInBook", [id, n, l, g]) }
        function placeEditOk(id, name, variants) { return true }
        function removePlace(id) { return call("removePlace", [id]) }
        function shootSceneAt(l) { return call("shootSceneAt", [l]) }
        // Makes the location, as the project then lists it.
        // The venue a new location starts with: a place named so is outdoors.
        function newVenue(place) { return place === "wiese-ort" ? "outdoor" : "indoor" }
        function addLocation(n, v, w, d, h, site) {
            const project = JSON.parse(projectJson)
            if (outside) {
                project.locations.push({ id: "fremd", name: "Fremd", width: 10, depth: 8, height: 2.6, scenes: 0 })
            }
            project.locations.push({ id: "neu", name: n, width: 10, depth: 8, height: 2.6, scenes: 0 })
            projectJson = JSON.stringify(project)

            return call("addLocation", [n, v]) ? "neu" : ""
        }
        function setNumbering(name) { return call("setNumbering", [name]) }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ProjectDialog {
            controller: fake
            texts: de
        }
    }

    function init() {
        // A call the fake lacks shows up as a TypeError only.
        failOnWarning(/TypeError/)
        fake.status = ""
        fake.accept = true
        fake.outside = false
        fake.calls = []
        fake.projectJson = fake.fixture
    }

    // The dialog open on the tab of the scripted locations, `id` selected ("" for none).
    function make(id) {
        const pd = createTemporaryObject(dialogComponent, tc)
        verify(pd)
        pd.open()
        tryCompare(findChild(pd, "dialog"), "opened", true)
        findChild(pd, "tabs").activated(1)
        findChild(pd, "placeList").currentId = id
        wait(0)
        return pd
    }

    function rowOf(pd, index) {
        const rows = findChild(findChild(pd, "placeList"), "rows")
        rows.positionViewAtIndex(index, ListView.Beginning)
        return rows.itemAtIndex(index)
    }

    function chips(parent, name) {
        const out = []
        for (let i = 0; i < parent.children.length; ++i) {
            if (parent.children[i].objectName === name) {
                out.push(parent.children[i].text)
            }
        }
        return out
    }

    function test_the_tab_sits_between_the_scenes_and_the_locations() {
        const tabs = findChild(make(""), "tabs")

        compare(tabs.model, ["Szenen", "Spielorte", "Drehorte", "Figuren", "Einstellungen", "Datenblatt (Set)", "Wörter"])
        compare(tabs.counts, ["4", "2", "2", "0", "", "", ""])
    }

    // Every tab shows whole at the width of the window of the screenshots (1440 x 900).
    function test_the_four_tabs_fit_their_column() {
        const pd = make("")
        const tabs = findChild(pd, "tabs")

        verify(tabs.width >= tabs.implicitWidth, tabs.width + " < " + tabs.implicitWidth)
        verify(!tabs.moreAfter)
    }

    function test_a_row_names_its_location_and_its_scenes() {
        const pd = make("")

        compare(findChild(rowOf(pd, 0), "listRowText").text, "Sängersaal")
        compare(findChild(rowOf(pd, 0), "listRowSubtitle").text, "Sängersaal · 1 Szene")
        verify(!findChild(rowOf(pd, 0), "noLocation").visible)
        compare(findChild(rowOf(pd, 1), "listRowSubtitle").text, "2 Szenen")
        verify(findChild(rowOf(pd, 1), "noLocation").visible)
        compare(findChild(rowOf(pd, 1), "noLocation").text, "noch kein Drehort")
    }

    function test_there_is_no_new_button() {
        verify(!findChild(findChild(make(""), "placeList"), "add").visible)
    }

    function test_the_form_shows_the_spellings_the_location_and_the_scenes() {
        const form = findChild(make("saal-ort"), "placeForm")

        verify(form.visible)
        compare(findChild(form, "nameField").text, "Sängersaal")
        compare(chips(findChild(form, "variantChips"), "variant"), ["SAAL"])
        // KanteChip fills `%1` with the chip's text itself.
        compare(findChild(findChild(form, "variantChips"), "variant").removeText, "%1 entfernen")
        const box = findChild(form, "locationBox")
        compare(box.model, ["Noch kein Drehort", "Burghof", "Sängersaal"])
        compare(box.currentIndex, 2)
        compare(findChild(form, "sceneNumbers").text, "Szenen hier: 12")
    }

    function test_a_place_without_location_starts_on_the_first_entry() {
        const form = findChild(make("burg-ort"), "placeForm")

        compare(findChild(form, "locationBox").currentIndex, 0)
        compare(findChild(form, "sceneNumbers").text, "Szenen hier: 13, 14")
    }

    function test_apply_sends_the_spellings_and_the_location() {
        const form = findChild(make("saal-ort"), "placeForm")
        const field = findChild(form, "variantField")

        field.text = " Saal 2 "
        field.accepted()
        field.text = "saal"
        field.accepted()
        compare(chips(findChild(form, "variantChips"), "variant"), ["SAAL", "Saal 2"])

        findChild(form, "locationBox").currentIndex = 1
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPlace", "saal-ort", "Sängersaal", JSON.stringify(["SAAL", "Saal 2"]), "hof", ""]])
    }

    function test_the_group_field_hints_the_derived_group_and_overrides_it() {
        const form = findChild(make("burg-ort"), "placeForm")
        const field = findChild(form, "groupField")

        compare(field.text, "")
        compare(field.placeholderText, "Burg")

        field.text = "Schloss"
        findChild(form, "apply").clicked()
        field.text = ""
        findChild(form, "apply").clicked()

        compare(fake.calls, [
            ["editPlace", "burg-ort", "Burg", "[]", "", "Schloss"],
            ["editPlace", "burg-ort", "Burg", "[]", "", ""]
        ])
    }

    function test_a_group_set_by_hand_shows_in_the_field() {
        const project = JSON.parse(fake.projectJson)
        project.places[0].group = "Halle"
        fake.projectJson = JSON.stringify(project)

        const form = findChild(make("saal-ort"), "placeForm")

        compare(findChild(form, "groupField").text, "Halle")
        compare(findChild(form, "groupField").placeholderText, "Sängersaal")
    }

    // K-30: a changed name offers to change the headings of the book too, set from the start.
    function test_a_changed_name_offers_the_book_with_a_tick() {
        const form = findChild(make("saal-ort"), "placeForm")
        const tick = findChild(form, "renameBook")
        const field = findChild(form, "nameField")

        verify(!tick.visible)
        field.text = "Festsaal"
        verify(tick.visible)
        verify(tick.checked)
        compare(tick.text, "Auch in 2 Szenenköpfen ändern")
        field.text = "SÄNGERSAAL"
        verify(!tick.visible, "the same name is no rename")
    }

    function test_apply_with_the_tick_renames_the_book_too() {
        const form = findChild(make("saal-ort"), "placeForm")

        findChild(form, "nameField").text = "Festsaal"
        findChild(form, "locationBox").currentIndex = 1
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPlaceInBook", "saal-ort", "Festsaal", "hof", ""]])
    }

    function test_apply_without_the_tick_changes_the_list_only() {
        const form = findChild(make("saal-ort"), "placeForm")

        findChild(form, "nameField").text = "Festsaal"
        findChild(form, "renameBook").checked = false
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPlace", "saal-ort", "Festsaal", JSON.stringify(["SAAL"]), "saal", ""]])
    }

    function test_a_place_no_heading_names_has_no_tick() {
        const form = findChild(make("burg-ort"), "placeForm")

        findChild(form, "nameField").text = "Festung"

        verify(!findChild(form, "renameBook").visible)
    }

    function test_a_spelling_typed_but_not_entered_counts_and_a_cross_takes_one_away() {
        const form = findChild(make("saal-ort"), "placeForm")

        findChild(findChild(form, "variantChips"), "variant").removeRequested()
        findChild(form, "variantField").text = "HALLE"
        findChild(form, "locationBox").currentIndex = 0
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPlace", "saal-ort", "Sängersaal", JSON.stringify(["HALLE"]), "", ""]])
    }

    function test_delete_asks_and_a_refusal_shows_here() {
        const form = findChild(make("burg-ort"), "placeForm")
        fake.accept = false

        findChild(form, "remove").clicked()
        compare(findChild(form, "removeAsk").visible, true)
        compare(findChild(form, "removeAsk").text, "Spielort Burg löschen?")
        findChild(form, "confirmRemove").clicked()

        compare(fake.calls, [["removePlace", "burg-ort"]])
        compare(findChild(form, "error").text, "Refused")
        verify(form.visible)
    }

    function sceneForm(id) {
        const pd = createTemporaryObject(dialogComponent, tc)
        pd.open()
        tryCompare(findChild(pd, "dialog"), "opened", true)
        findChild(pd, "sceneList").currentId = id
        wait(0)
        return findChild(pd, "sceneForm")
    }

    function test_the_scene_follows_its_scripted_location_first() {
        const form = sceneForm("s12")
        const box = findChild(form, "locationBox")

        compare(findChild(form, "placeName").text, "Sängersaal")
        compare(box.model, ["Wie Spielort: Sängersaal", "Burghof", "Sängersaal"])
        compare(box.currentIndex, 0)

        findChild(form, "apply").clicked()
        compare(fake.calls, [["editScene", "s12", ""]])
    }

    function test_the_first_entry_says_when_the_place_has_no_location() {
        const form = sceneForm("s13")

        compare(findChild(form, "locationBox").model[0], "Wie Spielort (noch kein Drehort)")
        verify(findChild(form, "apply").enabled)
        findChild(form, "apply").clicked()
        compare(fake.calls, [["editScene", "s13", ""]])
    }

    function test_a_scene_with_its_own_location_shows_and_keeps_it() {
        const form = sceneForm("s14")

        compare(findChild(form, "locationBox").currentIndex, 1)
        findChild(form, "apply").clicked()
        compare(fake.calls, [["editScene", "s14", "hof"]])
    }

    function test_a_scene_without_a_scripted_location_shows_a_dash() {
        const form = sceneForm("s15")

        compare(findChild(form, "placeName").text, "—")
        compare(findChild(form, "locationBox").model[0], "Wie Spielort (noch kein Drehort)")
    }

    function test_the_scene_list_marks_an_own_location() {
        const pd = make("")
        findChild(pd, "tabs").activated(0)
        const rows = findChild(findChild(pd, "sceneList"), "rows")

        compare(rows.itemAtIndex(0).meta, "")
        compare(rows.itemAtIndex(0).subtitle, "Sängersaal")
        compare(rows.itemAtIndex(2).subtitle, "Burghof · eigener Drehort")
    }

    // The empty state of a scene without a location makes one: the dialog opens on a form with
    // the name, and the new location goes to the scripted location.
    function test_a_new_location_from_the_plan_goes_to_the_place() {
        const pd = createTemporaryObject(dialogComponent, tc)
        pd.openNewLocation("Burg", "burg-ort")
        tryCompare(findChild(pd, "dialog"), "opened", true)
        const form = findChild(pd, "locationForm")

        compare(findChild(pd, "tabs").currentIndex, 2)
        verify(form.visible)
        compare(findChild(form, "nameField").text, "Burg")

        findChild(form, "apply").clicked()
        compare(fake.calls, [["addLocation", "Burg", "indoor"], ["editPlace", "burg-ort", "Burg", "[]", "neu", ""]])
        tryCompare(findChild(pd, "dialog"), "opened", false)
    }

    // D-58: the venue the session names for the scripted location is the form's start.
    function test_a_new_location_from_an_exterior_place_starts_outdoors() {
        const pd = createTemporaryObject(dialogComponent, tc)
        pd.openNewLocation("Wiese", "wiese-ort")
        tryCompare(findChild(pd, "dialog"), "opened", true)
        const form = findChild(pd, "locationForm")

        compare(findChild(form, "venueBox").currentIndex, 1)
        verify(!findChild(form, "roomHeightField").visible)

        findChild(form, "apply").clicked()
        compare(fake.calls[0], ["addLocation", "Wiese", "outdoor"])
    }

    function test_a_new_location_without_a_place_goes_to_the_scene() {
        const pd = createTemporaryObject(dialogComponent, tc)
        pd.openNewLocation("", "")
        tryCompare(findChild(pd, "dialog"), "opened", true)
        const form = findChild(pd, "locationForm")

        findChild(form, "nameField").text = "Keller"
        findChild(form, "apply").clicked()

        compare(fake.calls, [["addLocation", "Keller", "indoor"], ["shootSceneAt", "neu"]])
    }

    // A location another program added while the form is open is not the one made.
    function test_a_location_from_outside_is_not_linked() {
        fake.outside = true
        const pd = createTemporaryObject(dialogComponent, tc)
        pd.openNewLocation("", "")
        tryCompare(findChild(pd, "dialog"), "opened", true)
        const form = findChild(pd, "locationForm")

        findChild(form, "nameField").text = "Keller"
        findChild(form, "apply").clicked()

        compare(fake.calls, [["addLocation", "Keller", "indoor"], ["shootSceneAt", "neu"]])
    }

    // Types `text` key by key into the item that has the focus.
    function typeKeys(text) {
        for (const c of text) {
            keyClick(c)
        }
    }

    // D-62: typing narrows the locations; Enter takes the first match, Apply sends it.
    function test_typing_narrows_the_locations_of_a_place_and_a_pick_is_sent() {
        const form = findChild(make("saal-ort"), "placeForm")
        const box = findChild(form, "locationBox")

        box.forceActiveFocus()
        verify(box.activeFocus)
        typeKeys("hof")
        compare(box.matches.map(i => box.textAt(i)), ["Burghof"])
        keyClick(Qt.Key_Return)
        compare(box.currentText, "Burghof")
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPlace", "saal-ort", "Sängersaal", JSON.stringify(["SAAL"]), "hof", ""]])
    }

    // D-62: "Wie Spielort" stays in the list and can be picked back by typing.
    function test_typing_narrows_the_locations_of_a_scene_and_the_first_entry_stays_pickable() {
        const form = sceneForm("s14")
        const box = findChild(form, "locationBox")

        box.forceActiveFocus()
        typeKeys("saal")
        compare(box.matches.map(i => box.textAt(i)), ["Sängersaal"])
        keyClick(Qt.Key_Return)
        findChild(form, "apply").clicked()
        compare(fake.calls, [["editScene", "s14", "saal"]])

        fake.calls = []
        box.forceActiveFocus()
        keyClick(Qt.Key_A, Qt.ControlModifier)
        typeKeys("wie")
        compare(box.matches.map(i => box.textAt(i)), ["Wie Spielort (noch kein Drehort)"])
        keyClick(Qt.Key_Return)
        findChild(form, "apply").clicked()
        compare(fake.calls, [["editScene", "s14", ""]])
    }
}
