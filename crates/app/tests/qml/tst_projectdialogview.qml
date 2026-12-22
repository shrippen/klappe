import QtQuick
import "FormChoices.js" as FormChoices
import QtTest
import "../../qml"

// ProjectDialog (D-57): its size in a small window, the settings tab, the rows of the lists
// (a long location name, the scripted locations of a location).
TestCase {
    id: tc
    name: "ProjectDialogView"
    width: 1280
    height: 720
    when: windowShown
    visible: true

    readonly property string longName: "Wartburg und Umgebung mit Burghof, Sängersaal, Vorburg und dem ganzen Wald dahinter bis hinunter zum Fluss und weiter in das Tal mit allen Wiesen"
    readonly property int settingsTab: 4

    QtObject {
        id: fake
        property string status: ""
        property string choicesJson: FormChoices.json
        property string sceneId: "s1"
        property string title: "Wartburg"
        property string projectJson: fixture
        readonly property string fixture: JSON.stringify({
            scenes: [
                { id: "s1", number: "12", ownNumber: "12", heading: "INT. SÄNGERSAAL – TAG", location: "lang", locationName: tc.longName, ownLocation: false, place: "Saal" },
                { id: "s2", number: "13", ownNumber: "13", heading: "EXT. HOF", location: "lang", locationName: tc.longName, ownLocation: true, place: "Hof" }
            ],
            places: [
                { id: "saal", name: "Saal", group: "", derived_group: "Saal", variants: [], location: "lang", location_name: tc.longName, scenes: ["12"] },
                { id: "hof", name: "Burghof", group: "", derived_group: "Burghof", variants: [], location: "lang", location_name: tc.longName, scenes: ["13"] },
                { id: "wald", name: "Wald", group: "", derived_group: "Wald", variants: [], location: "", location_name: "", scenes: [] }
            ],
            locations: [
                { id: "lang", name: tc.longName, width: 10, depth: 8, height: 2.6, scenes: 2,
                  places: [{ id: "saal", name: "Saal" }, { id: "hof", name: "Burghof" }] },
                { id: "leer", name: "Keller", width: 6, depth: 6, height: 2.6, scenes: 0, places: [] }
            ],
            folder: { path: "/home/a/Filme/Wartburg.klappe", short: "~/Filme/Wartburg.klappe",
                      url: "file:///home/a/Filme/Wartburg.klappe", draft: false, matches: true },
            numbering: "scene",
            numberings: ["scene", "camera", "group"],
            papers: [{ id: "a4", label: "A4" }],
            script_papers: ["a4"],
            script: { language: "de", words: "local", paper: "a4", contd_after_action: false, line_slack: "off", scene_numbering: "locked", first_scene: 1 },
            vfx: [{ id: "hdri", name: "HDRI" }],
            characters: [{ id: "e", name: "Elisabeth", short: "E", color: "purple", group: 0, size: null, aliases: [] }]
        })

        property var calls: []
        function clearStatus() { status = "" }
        function samePlaceName(a, b) { return a === b }
        // The session's verdict on an edit of a place, as `placeEditOk` gives it.
        property bool editOk: true
        property var editAsked: []
        function placeEditOk(id, name, variants) {
            editAsked.push([id, name, variants])
            return editOk
        }
        function newVenue(place) { return "indoor" }
        function addLocation(n, v, w, d, h, site) {
            calls.push(["addLocation", n, v, w, d, h, site])
            return "neu"
        }
        function editPlace(id, n, v, l, g) {
            calls.push(["editPlace", id, n, v, l, g])
            return true
        }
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
        fake.projectJson = fake.fixture
    }

    function opened() {
        const pd = createTemporaryObject(dialogComponent, tc)
        verify(pd)
        pd.open()
        const dialog = findChild(pd, "dialog")
        tryCompare(dialog, "opened", true)
        return pd
    }

    function showTab(pd, index) {
        findChild(pd, "tabs").activated(index)
        wait(0)
    }

    // The rect of `item` in the window.
    function rect(item) {
        const at = item.mapToItem(null, 0, 0)
        return { x: at.x, y: at.y, w: item.width, h: item.height }
    }

    function rectOf(popup) {
        return { x: popup.x, y: popup.y, w: popup.width, h: popup.height }
    }

    function within(inner, outer) {
        return inner.x >= outer.x && inner.y >= outer.y
            && inner.x + inner.w <= outer.x + outer.w && inner.y + inner.h <= outer.y + outer.h
    }

    function test_the_dialog_fits_a_small_window_with_its_close_button() {
        // A long checklist makes the settings taller than the window.
        const project = JSON.parse(fake.fixture)
        project.vfx = Array.from({ length: 30 }, (_, i) => ({ id: "p" + i, name: "Point " + i }))
        fake.projectJson = JSON.stringify(project)
        const pd = opened()
        const dialog = findChild(pd, "dialog")
        const window = { x: 0, y: 0, w: tc.width, h: tc.height }

        // The settings are the tallest content.
        showTab(pd, settingsTab)
        verify(dialog.height < dialog.implicitHeight, "the content is taller than the window")
        verify(within(rectOf(dialog), window), JSON.stringify(rectOf(dialog)))
        verify(rectOf(dialog).y > 0)
        const close = dialog.rejectButton()
        verify(close.visible)
        verify(within(rect(close), window), JSON.stringify(rect(close)))
        // The content scrolls, the button stays below it.
        verify(rect(close).y >= rect(findChild(pd, "settings")).y)
    }

    function test_the_settings_tab_holds_numbering_vfx_and_script_setup() {
        const pd = opened()

        for (const name of ["numberingBox", "vfxPoints", "scriptSetup"]) {
            verify(!findChild(pd, name).visible, name + " is not on the scene tab")
        }

        showTab(pd, settingsTab)
        for (const name of ["numberingBox", "vfxPoints", "scriptSetup"]) {
            verify(findChild(pd, name).visible, name)
        }
        verify(!findChild(pd, "sceneForm").visible)
        verify(!findChild(pd, "pick").visible)
        compare(findChild(pd, "tabs").model[settingsTab], "Einstellungen")
        compare(findChild(pd, "tabs").counts[settingsTab], "")
    }

    // D-67: the project's name and folder come first, before the shot numbers.
    function test_the_settings_tab_starts_with_the_project_title_and_folder() {
        const pd = opened()

        verify(!findChild(pd, "projectFolder").visible, "not on the scene tab")
        showTab(pd, settingsTab)
        verify(findChild(pd, "projectFolder").visible)
        compare(findChild(pd, "projectTitle").text, "Wartburg")
        compare(findChild(pd, "projectPath").text, "~/Filme/Wartburg.klappe")
        verify(rect(findChild(pd, "projectFolder")).y < rect(findChild(pd, "numberingBox")).y)
    }

    function test_a_long_location_name_leaves_the_heading_its_room() {
        const pd = opened()
        const rows = findChild(findChild(pd, "sceneList"), "rows")

        for (let i = 0; i < 2; i++) {
            tryVerify(() => rows.itemAtIndex(i) !== null)
            const row = rows.itemAtIndex(i)
            const heading = findChild(row, "listRowText")
            const second = findChild(row, "listRowSubtitle")

            verify(heading.visible)
            verify(heading.width > 0)
            verify(heading.text.indexOf("INT.") === 0 || heading.text.indexOf("EXT.") === 0)
            verify(second.visible)
            verify(second.text.indexOf(tc.longName) >= 0)
            // Cut with "…" and inside the list.
            verify(second.truncated)
            verify(within(rect(second), rect(rows)), JSON.stringify(rect(second)))
            verify(within(rect(heading), rect(rows)))
        }
        // The own location keeps its wording; a scene at its scripted location only names it.
        verify(findChild(rows.itemAtIndex(1), "listRowSubtitle").text.endsWith("eigener Drehort"))
        verify(!findChild(rows.itemAtIndex(0), "listRowSubtitle").text.endsWith("eigener Drehort"))
    }

    function test_a_location_row_names_its_scripted_locations() {
        const pd = opened()
        showTab(pd, 2)
        const rows = findChild(findChild(pd, "locationList"), "rows")

        tryVerify(() => rows.itemAtIndex(1) !== null)
        compare(findChild(rows.itemAtIndex(0), "listRowSubtitle").text, "Saal, Burghof · 10 × 8 m")
        compare(findChild(rows.itemAtIndex(1), "listRowSubtitle").text, "keine Spielorte · 6 × 6 m")
    }

    function test_the_location_form_lists_its_places_and_a_click_opens_one() {
        const pd = opened()
        showTab(pd, 2)
        const list = findChild(pd, "locationList")
        list.currentId = "lang"
        const form = findChild(pd, "locationForm")
        const chips = findChild(form, "placeChips")

        verify(chips.visible)
        compare(chips.children.filter(c => c.objectName === "placeChip").map(c => c.text), ["Saal", "Burghof"])
        verify(!findChild(form, "noPlaces").visible)

        const chip = chips.children.find(c => c.text === "Burghof")
        chip.clicked()

        compare(findChild(pd, "tabs").currentIndex, 1)
        compare(findChild(pd, "placeList").currentId, "hof")
        verify(findChild(pd, "placeForm").visible)

        showTab(pd, 2)
        list.currentId = "leer"
        verify(findChild(form, "noPlaces").visible)
        verify(!findChild(form, "placeChips").children.some(c => c.objectName === "placeChip"))
    }

    // A scripted location without a location offers to make one named like itself; once
    // made, it is the place's and the dialog stays on that place.
    function test_a_place_without_a_location_makes_one_named_like_itself() {
        fake.calls = []
        const pd = opened()
        showTab(pd, 1)
        findChild(pd, "placeList").currentId = "wald"
        const form = findChild(pd, "placeForm")
        const make = findChild(form, "newLocation")

        verify(make.visible)
        compare(make.text, "Drehort „Wald“ anlegen")
        make.clicked()

        compare(findChild(pd, "tabs").currentIndex, 2)
        const location = findChild(pd, "locationForm")
        verify(location.visible)
        compare(findChild(location, "nameField").text, "Wald")

        findChild(location, "apply").clicked()
        compare(fake.calls[0], ["addLocation", "Wald", "indoor", "10", "8", "2,6", '["","",""]'])
        // The controller answers with the id of the new location: the place gets it.
        compare(fake.calls[1], ["editPlace", "wald", "Wald", "[]", "neu", ""])

        verify(findChild(pd, "dialog").opened)
        compare(findChild(pd, "tabs").currentIndex, 1)
        compare(findChild(pd, "placeList").currentId, "wald")

        // One with a location has no such button.
        findChild(pd, "placeList").currentId = "saal"
        verify(!findChild(form, "newLocation").visible)
    }

    // The new location takes the name the field holds, not the saved one, and the place keeps
    // what was typed and not applied yet (a name, a spelling) once it has its location (#431).
    function test_making_a_location_keeps_the_unsaved_edits_of_the_place() {
        fake.calls = []
        const pd = opened()
        showTab(pd, 1)
        findChild(pd, "placeList").currentId = "wald"
        const form = findChild(pd, "placeForm")
        findChild(form, "nameField").text = "Märchenwald"
        findChild(form, "variantField").text = "WALD 2"
        const make = findChild(form, "newLocation")

        compare(make.text, "Drehort „Märchenwald“ anlegen")
        make.clicked()

        const location = findChild(pd, "locationForm")
        compare(findChild(location, "nameField").text, "Märchenwald")
        findChild(location, "apply").clicked()

        compare(fake.calls[1], ["editPlace", "wald", "Märchenwald", '["WALD 2"]', "neu", ""])
    }

    // The button is only for an edit the session takes: else the location would be made and
    // the assignment refused (#435). The form asks with what it holds, a spelling typed and not
    // yet entered included.
    function test_the_new_location_button_follows_the_sessions_verdict() {
        const pd = opened()
        showTab(pd, 1)
        findChild(pd, "placeList").currentId = "wald"
        const form = findChild(pd, "placeForm")
        const make = findChild(form, "newLocation")
        verify(make.enabled)

        findChild(form, "nameField").text = "Wald 2"
        findChild(form, "variantField").text = "Wald 2"
        fake.editAsked = []
        fake.editOk = false
        verify(!make.enabled)
        compare(fake.editAsked[fake.editAsked.length - 1], ["wald", "Wald 2", '["Wald 2"]'])

        fake.editOk = true
        verify(make.enabled)
    }

    Component {
        id: sceneFormComponent
        SceneEditor {
            texts: de
            controller: fake
            locations: []
            places: []
            item: ({ id: "s", number: "1", ownNumber: "1", heading: "INT. SAAL – TAG", place: "Saal", location: "", ownLocation: false })
        }
    }

    // In a narrow window the scene form keeps to its width: the long label of the time zone
    // wraps and the sun's hint with it, nothing is cut at the right (#431).
    function test_the_scene_form_keeps_its_width_in_a_narrow_window() {
        const form = createTemporaryObject(sceneFormComponent, tc, { width: 300 })
        for (const name of ["sunOffsetLabel", "sunHint"]) {
            const part = findChild(form, name)
            // Laid out: at width 0 the check below holds for any text.
            tryVerify(() => part.width > 0)
            const right = part.mapToItem(form, part.width, 0).x
            verify(right <= form.width, name + " ends at " + right + " of " + form.width)
        }
        verify(findChild(form, "sunOffsetLabel").height > 2 * findChild(form, "sunOffsetLabel").contentHeight / 3)
    }
}
