import QtQuick
import QtTest
import "../../qml"

// ProjectDialog (D-08): a change that alters the script says so first, a delete asks; the numbering,
// the VFX checklist and the screenplay setup of the project form.
ProjectDialogCase {
    id: tc
    name: "ProjectChanges"

    // D-08: a change that alters the script text says what changes there, and waits.
    function test_a_rename_warns_before_it_changes_the_script() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)
        const form = select(pd, "characterList", "characterForm", "elisabeth")
        fake.changes = [{ kind: "cue", from: "ELISABETH", to: "ELISE", count: 3 }]

        findChild(form, "nameField").text = "Elise"
        press(form, "apply")

        const warning = findChild(form, "warning")
        verify(warning.visible)
        verify(warning.text.indexOf("3 Stellen: ELISABETH → ELISE") >= 0)
        verify(warning.text.indexOf("Rückgängig") >= 0)
        compare(fake.calls, [])
        verify(!findChild(form, "apply").enabled)

        press(form, "cancelChange")
        verify(!warning.visible)
        compare(fake.calls, [])

        press(form, "apply")
        press(form, "confirmChange")
        compare(fake.calls, [["editCharacter", "elisabeth", "Elise", "E", "purple", 0, "", "[]"]])
        verify(!warning.visible)
    }

    // The warning describes the fields as they were: typing more would change what is applied.
    function test_the_fields_wait_while_the_warning_stands() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)
        const form = select(pd, "characterList", "characterForm", "elisabeth")
        fake.changes = [{ kind: "cue", from: "ELISABETH", to: "ELISE", count: 3 }]
        const field = findChild(form, "nameField")
        verify(field.enabled)

        field.text = "Elise"
        press(form, "apply")
        verify(findChild(form, "warning").visible)
        verify(!field.enabled)

        press(form, "cancelChange")
        verify(field.enabled)
    }

    function test_a_new_scene_head_names_heading_and_number() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "sceneForm")
        fake.changes = [
            { kind: "heading", from: "INT. SÄNGERSAAL – TAG", to: "INT. SÄNGERSAAL – NACHT", count: 1 },
            { kind: "number", from: "#12#", to: "#12A#", count: 1 }
        ]

        findChild(form, "numberField").text = "12A"
        findChild(form, "headingField").text = "INT. SÄNGERSAAL – NACHT"
        press(form, "apply")

        const text = findChild(form, "warning").text
        verify(text.indexOf("Szenenkopf: INT. SÄNGERSAAL – TAG → INT. SÄNGERSAAL – NACHT") >= 0)
        verify(text.indexOf("Szenennummer: #12# → #12A#") >= 0)
        compare(fake.calls, [])

        press(form, "confirmChange")
        compare(fake.calls.length, 1)
        compare(fake.calls[0][0], "editScene")
    }

    function test_one_place_reads_in_the_singular() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)
        const form = select(pd, "characterList", "characterForm", "burgvogt")
        fake.changes = [{ kind: "cue", from: "BURGVOGT", to: "VOGT", count: 1 }]

        findChild(form, "nameField").text = "Vogt"
        press(form, "apply")

        verify(findChild(form, "warning").text.indexOf("1 Stelle: BURGVOGT → VOGT") >= 0)
    }

    function test_no_warning_without_a_change_in_the_text() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)
        const form = select(pd, "characterList", "characterForm", "elisabeth")

        findChild(form, "colorPicker").picked(3)
        press(form, "apply")

        verify(!findChild(form, "warning").visible)
        compare(fake.calls.length, 1)
    }

    function test_deleting_asks_first() {
        const pd = make()
        opened(pd)
        const form = select(pd, "sceneList", "sceneForm", "szene-013")
        const ask = findChild(form, "removeAsk")

        press(form, "remove")
        verify(ask.visible)
        compare(fake.calls, [])
        compare(ask.text,
                "Szene 13 EXT. HOF löschen? Ihre Pläne gehen verloren; Rückgängig stellt sie wieder her.")

        press(form, "cancelRemove")
        verify(!ask.visible)
        compare(fake.calls, [])

        press(form, "remove")
        press(form, "confirmRemove")
        compare(fake.calls, [["removeScene", "szene-013"]])
    }

    function test_each_list_deletes_its_own_kind() {
        const pd = make()
        opened(pd)

        showTab(pd, 2)
        const place = select(pd, "locationList", "locationForm", "hof")
        press(place, "remove")
        compare(findChild(place, "removeAsk").text, "Drehort Burghof löschen? 1 Szene verliert ihren Drehort. Rückgängig mit Strg+Z.")
        press(place, "confirmRemove")

        showTab(pd, 3)
        const person = select(pd, "characterList", "characterForm", "burgvogt")
        press(person, "remove")
        compare(findChild(person, "removeAsk").text, "Figur Burgvogt löschen?")
        press(person, "confirmRemove")

        compare(fake.calls, [["removeLocation", "hof"], ["removeCharacter", "burgvogt"]])
    }

    function test_a_refused_delete_shows_the_message_in_the_form() {
        const pd = make()
        opened(pd)
        fake.accept = false
        showTab(pd, 2)

        const form = select(pd, "locationList", "locationForm", "hof")
        press(form, "remove")
        press(form, "confirmRemove")

        verify(findChild(pd, "dialog").opened)
        verify(form.visible)
        compare(findChild(form, "error").text, "Refused")
    }

    // The script's cards hand an entry on: the dialog opens on it.
    function test_it_opens_on_the_entry_of_a_card() {
        const pd = make()

        pd.openAt("character", "burgvogt")
        tryCompare(findChild(pd, "dialog"), "opened", true)

        compare(findChild(pd, "tabs").currentIndex, 3)
        compare(listOf(pd, "characterList").currentId, "burgvogt")
        const form = findChild(pd, "characterForm")
        verify(form.visible)
        compare(findChild(form, "nameField").text, "Burgvogt")

        pd.openAt("scene", "szene-013")
        compare(findChild(pd, "tabs").currentIndex, 0)
        compare(findChild(findChild(pd, "sceneForm"), "headingField").text, "EXT. HOF")
    }

    function test_the_lists_follow_the_project() {
        const pd = make()
        opened(pd)

        fake.projectJson = JSON.stringify({ scenes: [], locations: [], characters: [] })

        verify(findChild(listOf(pd, "sceneList"), "empty").visible)
        compare(findChild(listOf(pd, "sceneList"), "rows").count, 0)
        compare(findChild(listOf(pd, "characterList"), "empty").text, "Noch keine Figuren.")
    }

    // LH-76: the scheme of the shot numbers is a project setting, named with its example.
    function test_the_numbering_scheme_is_chosen_in_the_project() {
        const pd = make()
        opened(pd)
        showTab(pd, 4)
        const box = findChild(pd, "numberingBox")

        compare(box.count, 3)
        compare(box.currentIndex, 0)
        verify(box.textAt(1).indexOf("12A.3") >= 0)

        box.currentIndex = 2
        box.activated(2)

        compare(fake.calls, [["setNumbering", "group"]])
    }

    // LH-125: the VFX checklist is a project setting, with the project's points.
    function test_the_vfx_checklist_is_in_the_project_form() {
        const pd = make()
        opened(pd)
        showTab(pd, 4)
        const vfx = findChild(pd, "vfxPoints")

        compare(vfx.points.length, 0)

        fake.projectJson = JSON.stringify({ scenes: [], locations: [], characters: [],
            vfx: [{ id: "hdri", name: "HDRI" }, { id: "screen", name: "Green-/Bluescreen" }] })

        compare(vfx.points.length, 2)
        compare(findChild(findChild(vfx, "vfxRow_screen"), "vfxName").text, "Green-/Bluescreen")
        findChild(findChild(vfx, "vfxRow_hdri"), "vfxRemove").clicked()

        compare(fake.calls, [["removeVfxPoint", "hdri"]])
    }

    // DN-05, DB-31, DB-33: the project form has the screenplay's setup, in the papers it offers.
    function test_the_screenplay_setup_is_in_the_project_form() {
        const pd = make()
        opened(pd)
        showTab(pd, 4)
        const form = findChild(pd, "scriptSetup")

        compare(findChild(form, "paperBox").model, ["A4", "Letter"])
        compare(findChild(form, "paperBox").currentIndex, 1)

        findChild(form, "paperBox").activated(0)
        compare(fake.calls, [["setScriptSetup", "de", "local", "a4", "off", "off", "locked", 1, "on"]])
    }
}
