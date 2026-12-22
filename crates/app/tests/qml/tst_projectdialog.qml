import QtQuick
import QtTest
import "../../qml"

// ProjectDialog (LH-01 to LH-03, D-08): what its lists show and what the forms of scenes and
// locations beside them send to the controller.
ProjectDialogCase {
    id: tc
    name: "ProjectDialog"

    function test_the_lists_show_their_rows() {
        const pd = make()
        opened(pd)

        compare(findChild(listOf(pd, "sceneList"), "rows").count, 2)
        compare(findChild(listOf(pd, "locationList"), "rows").count, 2)
        compare(findChild(listOf(pd, "characterList"), "rows").count, 3)
        verify(!findChild(listOf(pd, "sceneList"), "empty").visible)
    }

    function test_the_scene_on_view_is_selected_and_shown_on_request() {
        const pd = make()
        const dialog = opened(pd)
        const form = findChild(pd, "sceneForm")

        compare(listOf(pd, "sceneList").currentId, "m4djbtj6")
        verify(form.visible)
        compare(findChild(form, "numberField").text, "12")

        select(pd, "sceneList", "sceneForm", "szene-013")
        press(form, "show")

        compare(fake.calls, [["selectScene", "szene-013"]])
        tryCompare(dialog, "opened", false)
    }

    // A scene without a number is listed with its place; the form must not save that back.
    function test_a_counted_number_is_not_in_the_form() {
        const pd = make()
        const project = JSON.parse(fake.projectJson)
        project.scenes[0].number = "3"
        project.scenes[0].ownNumber = ""
        fake.projectJson = JSON.stringify(project)
        opened(pd)

        compare(findChild(findChild(pd, "sceneForm"), "numberField").text, "")
    }

    function test_the_form_waits_for_a_selection() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "locationForm")
        showTab(pd, 2)

        verify(!form.visible)
        verify(findChild(pd, "pick").visible)
        listOf(pd, "locationList").currentId = "hof"
        verify(form.visible)
        verify(!findChild(pd, "pick").visible)
        verify(findChild(form, "remove").visible)
    }

    function test_the_list_and_the_form_stand_side_by_side() {
        const pd = make()
        opened(pd)
        const list = listOf(pd, "sceneList")
        const form = findChild(pd, "sceneForm")

        const left = list.mapToItem(null, 0, 0)
        const right = form.mapToItem(null, 0, 0)
        verify(left.x + list.width <= right.x)
        // No dialog opens over this one for the form.
        verify(form.parent !== null)
        verify(!findChild(pd, "confirm"))
    }

    function test_a_new_scene_needs_a_number_and_sends_its_fields() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        press(listOf(pd, "sceneList"), "add")
        verify(form.visible)
        compare(form.title, "Neue Szene")
        verify(!findChild(form, "apply").enabled)
        verify(!findChild(form, "remove").visible)

        findChild(form, "numberField").text = "14"
        findChild(form, "headingField").text = "INT. TURM"
        verify(findChild(form, "apply").enabled)
        press(form, "apply")

        compare(fake.calls, [["addScene", "14", "INT. TURM", ""]])
        // Done: the form for a new entry closes.
        verify(!form.visible)
    }

    function test_a_second_new_entry_starts_empty() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        press(listOf(pd, "sceneList"), "add")
        findChild(form, "numberField").text = "14"
        press(form, "apply")
        press(listOf(pd, "sceneList"), "add")

        compare(findChild(form, "numberField").text, "")
    }

    function test_changing_only_the_heading_edits_without_moving() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        compare(findChild(form, "numberField").text, "12")
        // Follows its scripted location.
        compare(findChild(form, "locationBox").currentIndex, 0)

        findChild(form, "headingField").text = "INT. SÄNGERSAAL – NACHT"
        press(form, "apply")

        compare(fake.calls, [["editScene", "m4djbtj6", "12", "INT. SÄNGERSAAL – NACHT", "", '["","",""]']])
    }

    function test_another_location_is_one_edit() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        findChild(form, "locationBox").currentIndex = 1
        press(form, "apply")

        compare(fake.calls, [["editScene", "m4djbtj6", "12", "INT. SÄNGERSAAL – TAG", "hof", '["","",""]']])
    }

    // Another location keeps the plans on their set with their object ways (DB-51): the form
    // says nothing of dropped ways, and needs no location to exist first.
    function test_another_location_drops_no_object_ways() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        findChild(form, "locationBox").currentIndex = 1
        compare(findChild(form, "waysDropped"), null)
        compare(findChild(form, "needLocation"), null)
    }

    function test_a_refusal_keeps_the_form_with_the_message() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")
        fake.accept = false

        press(listOf(pd, "sceneList"), "add")
        findChild(form, "numberField").text = "12"
        press(form, "apply")

        verify(form.visible)
        verify(findChild(form, "error").visible)
        compare(findChild(form, "error").text, "Refused")
        compare(findChild(form, "numberField").text, "12")
    }

    function test_a_form_opens_without_the_last_message() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")
        fake.status = "Old"

        press(listOf(pd, "sceneList"), "add")

        verify(!findChild(form, "error").visible)
    }

    function test_a_location_form_sends_the_text_of_its_sizes() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "locationForm")
        showTab(pd, 2)

        press(listOf(pd, "locationList"), "add")
        verify(form.visible)
        compare(findChild(form, "widthField").text, "10")
        compare(findChild(form, "depthField").text, "8")
        compare(findChild(form, "roomHeightField").text, "2,6")
        findChild(form, "nameField").text = "Keller"
        findChild(form, "widthField").text = "6,5"
        findChild(form, "roomHeightField").text = "3"
        press(form, "apply")

        compare(fake.calls, [["addLocation", "Keller", "indoor", "6,5", "8", "3", '["","",""]']])
    }

    function test_a_location_edit_starts_with_its_values() {
        const pd = make()
        opened(pd)
        showTab(pd, 2)

        const form = select(pd, "locationList", "locationForm", "hof")

        compare(findChild(form, "nameField").text, "Burghof")
        compare(findChild(form, "widthField").text, "30")
        compare(findChild(form, "depthField").text, "20,5")
        compare(findChild(form, "roomHeightField").text, "3,2")
        press(form, "apply")
        compare(fake.calls, [["editLocation", "hof", "Burghof", "indoor", "30", "20,5", "3,2", '["","",""]']])
    }

    // D-58: a location outdoors has no room height; the form hides the field and sends the venue.
    function test_an_outdoor_location_has_no_room_height_field() {
        const pd = make()
        opened(pd)
        showTab(pd, 2)

        const form = select(pd, "locationList", "locationForm", "hof")
        const field = findChild(form, "roomHeightField")
        const venue = findChild(form, "venueBox")

        compare(venue.currentIndex, 0)
        verify(field.visible)
        venue.currentIndex = 1
        verify(!field.visible)
        press(form, "apply")

        compare(fake.calls, [["editLocation", "hof", "Burghof", "outdoor", "30", "20,5", "3,2", '["","",""]']])
    }

    // LH-52: the place of a location and its north are text; blank is no place.
    function test_a_location_form_sends_its_place_and_north() {
        const project = JSON.parse(fake.fixture)
        project.locations[0].latitude = 52.52
        project.locations[0].longitude = 13.405
        project.locations[0].north = 90
        fake.projectJson = JSON.stringify(project)
        const pd = make()
        opened(pd)
        showTab(pd, 2)

        const form = select(pd, "locationList", "locationForm", "hof")
        compare(findChild(form, "latitudeField").text, "52,52")
        compare(findChild(form, "longitudeField").text, "13,405")
        compare(findChild(form, "northField").text, "90")

        findChild(form, "northField").text = "-30"
        press(form, "apply")
        compare(fake.calls, [["editLocation", "hof", "Burghof", "indoor", "30", "20,5", "3,2", '["52,52","13,405","-30"]']])

        const other = select(pd, "locationList", "locationForm", "saengersaal")
        compare(findChild(other, "latitudeField").text, "")
        compare(findChild(other, "northField").text, "")
    }

    // LH-52: the form shows the stored place without loss, so a rename writes it back unchanged.
    function test_renaming_a_location_keeps_its_place_exactly() {
        const project = JSON.parse(fake.fixture)
        project.locations[0].latitude = 52.520008
        project.locations[0].longitude = 12.34
        project.locations[0].north = 33.25
        fake.projectJson = JSON.stringify(project)
        const pd = make()
        opened(pd)
        showTab(pd, 2)

        const form = select(pd, "locationList", "locationForm", "hof")
        findChild(form, "nameField").text = "Burghof 2"
        press(form, "apply")
        compare(fake.calls, [["editLocation", "hof", "Burghof 2", "indoor", "30", "20,5", "3,2", '["52,520008","12,34","33,25"]']])
    }

    // LH-52: date, time and offset of a scene are sent as typed.
    function test_a_scene_form_sends_its_date_time_and_offset() {
        const project = JSON.parse(fake.fixture)
        project.scenes[0].sunDate = "2026-06-21"
        project.scenes[0].sunTime = "14:30"
        project.scenes[0].sunOffset = "+02:00"
        fake.projectJson = JSON.stringify(project)
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")

        compare(findChild(form, "sunDateField").text, "2026-06-21")
        compare(findChild(form, "sunTimeField").text, "14:30")
        compare(findChild(form, "sunOffsetField").text, "+02:00")

        findChild(form, "sunTimeField").text = "09:15"
        press(form, "apply")
        compare(fake.calls, [["editScene", "m4djbtj6", "12", "INT. SÄNGERSAAL – TAG", "", '["2026-06-21","09:15","+02:00"]']])
    }
    // The dialog closed without Apply: what was typed is dropped, whatever changed meanwhile.
    function test_an_opened_dialog_shows_the_stored_scene_data() {
        return [{ tag: "nothing changed", change: false }, { tag: "changed elsewhere", change: true }]
    }

    function test_an_opened_dialog_shows_the_stored_scene(data) {
        const pd = make()
        const dialog = opened(pd)
        const form = findChild(pd, "sceneForm")
        findChild(form, "sunDateField").text = "2026-12-24"
        dialog.close()
        tryCompare(dialog, "visible", false)
        if (data.change) {
            const project = JSON.parse(fake.fixture)
            project.characters.pop()
            fake.projectJson = JSON.stringify(project)
        }

        opened(pd)

        compare(findChild(form, "sunDateField").text, "")
    }

    // A warning or a question still open belongs to what was typed, and goes with it.
    function test_an_opened_dialog_asks_nothing_data() {
        return [{ tag: "warning", ask: false }, { tag: "delete", ask: true }]
    }

    function test_an_opened_dialog_asks_nothing(data) {
        fake.changes = [{ kind: "heading", from: "INT. A", to: "INT. B", count: 1 }]
        const pd = make()
        const dialog = opened(pd)
        const form = findChild(pd, "sceneForm")
        if (data.ask) {
            form.ask()
        } else {
            form.apply()
        }
        verify(form.busy)
        dialog.close()
        tryCompare(dialog, "visible", false)

        opened(pd)

        verify(!form.busy)
    }
}
