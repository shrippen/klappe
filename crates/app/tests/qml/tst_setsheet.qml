import QtQuick
import QtTest
import "FormChoices.js" as FormChoices
import "../../qml"

// SetSheet (E-19 to E-23, LF-45): the days and faults from the set, and the editing of the
// template, lenses and filters, each as one JSON action for the controller's `editSet`.
TestCase {
    id: tc
    name: "SetSheet"
    width: 700
    height: 900
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property string status: ""
        property bool accept: true
        property string fromSetJson: ""
        property string fromSetConfigJson: ""
        property string choicesJson: FormChoices.json
        property var actions: []

        function editSet(json) {
            actions.push(JSON.parse(json))
            if (!accept) {
                status = "Refused"
            }
            return accept
        }
        function clearStatus() { status = "" }
    }

    TestTexts { id: de; language: "de" }

    readonly property var view: ({
        present: true,
        shots: [],
        days: [{ id: "d1", name: "DT01", date: "2026-12-03", takes: 4, splats: 2, open_points: 1 }],
        suggestions: [],
        faults: [{ device: "0000000b", text: "Die Datei des Geräts 0000000b ist nicht lesbar." }]
    })
    readonly property var config: ({
        present: true,
        fields: [
            { id: "take.iso", level: "take", label: "ISO", kind: "number", kind_text: "Zahl", enabled: true, required: false, carry: true, export_key: "iso", suggestions: [], own: false },
            { id: "5d0f", level: "take", label: "Notiz", kind: "text", kind_text: "Text", enabled: true, required: false, carry: false, export_key: "note", suggestions: [], own: true },
            { id: "splat.room", level: "splat", label: "Raum", kind: "text", kind_text: "Text", enabled: false, required: true, carry: false, export_key: "room", suggestions: [], own: false }
        ],
        lenses: [{ id: "l1", name: "35 mm", focal_mm: 35, optics: "spherical", squeeze: null }],
        filters: [{ id: "f1", name: "ND", strengths: ["0.3", "0.6"] }],
        gone: [{ kind: "lens", key: "l9", name: "85 mm" }],
        faults: []
    })

    Component {
        id: sheetComponent
        SetSheet {
            width: 700
            texts: de
            controller: fake
        }
    }

    function make(view, config) {
        fake.actions = []
        fake.accept = true
        fake.status = ""
        fake.fromSetJson = view ? JSON.stringify(view) : ""
        fake.fromSetConfigJson = config ? JSON.stringify(config) : ""
        const sheet = createTemporaryObject(sheetComponent, tc)
        verify(sheet)
        return sheet
    }

    function test_without_set_data_it_says_so() {
        const sheet = make(null, null)

        compare(findChild(sheet, "setNone").text, "Noch keine Daten vom Set.")
        compare(findChild(sheet, "setDay"), null)
    }

    function test_the_days_and_the_faults_show() {
        const sheet = make(view, config)

        compare(findChild(sheet, "setDayName").text, "DT01")
        compare(findChild(sheet, "setDayLine").text, "2026-12-03 · 4 Takes · 2 Splats · offen: 1")
        compare(findChild(sheet, "setFault").text, "Die Datei des Geräts 0000000b ist nicht lesbar.")
        verify(!findChild(sheet, "setNone").visible)
    }

    function test_the_fields_stand_under_their_level() {
        const sheet = make(view, config)

        verify(findChild(sheet, "setField_take.iso"))
        verify(findChild(sheet, "setField_5d0f"))
        verify(findChild(sheet, "setField_splat.room"))
        verify(!findChild(findChild(sheet, "setField_splat.room"), "setCarry").visible)
        verify(findChild(findChild(sheet, "setField_take.iso"), "setCarry").visible)
    }

    function test_a_switch_is_one_action() {
        const sheet = make(view, config)
        const box = findChild(findChild(sheet, "setField_take.iso"), "setRequired")

        box.toggled()

        compare(fake.actions.length, 1)
        compare(fake.actions[0], { action: "switch_field", id: "take.iso", switch: "required", on: box.checked })
    }

    function test_only_an_own_field_can_be_removed() {
        const sheet = make(view, config)

        verify(!findChild(findChild(sheet, "setField_take.iso"), "setRemoveField").visible)
        findChild(findChild(sheet, "setField_5d0f"), "setRemoveField").clicked()

        compare(fake.actions[0], { action: "remove_field", id: "5d0f" })
    }

    // A click must not be lost to the new list every change of the project brings.
    function test_a_new_list_keeps_the_rows() {
        const sheet = make(view, config)
        const names = ["setField_take.iso", "setLens_l1", "setFilter_f1"]
        const before = names.map(name => findChild(sheet, name))
        const next = JSON.parse(JSON.stringify(config))
        next.lenses[0].name = "36 mm"

        fake.fromSetConfigJson = JSON.stringify(next)

        names.forEach((name, i) => {
            verify(before[i], name)
            verify(findChild(sheet, name) === before[i], name + " was made anew")
        })
    }

    // As a click in the list does.
    function pick(box, index) {
        box.currentIndex = index
        box.activated(index)
    }

    // The choice lists come again with every change of the project (a new figure).
    function test_new_choices_keep_the_chosen_level_and_kind() {
        const sheet = make(view, config)
        const level = findChild(sheet, "setFieldLevel")
        const kind = findChild(sheet, "setFieldKind")
        pick(level, 3)
        pick(kind, 4)

        const next = JSON.parse(FormChoices.json)
        next.figure = [{ id: "c1", name: "Anna" }]
        fake.choicesJson = JSON.stringify(next)

        compare(level.currentIndex, 3)
        compare(kind.currentIndex, 4)
        fake.choicesJson = FormChoices.json
    }

    // The window stands before a project is open, and without one the lists are empty.
    function test_a_project_opened_later_keeps_the_default_level() {
        fake.choicesJson = ""
        const sheet = make(view, config)
        const add = () => {
            fake.actions = []
            findChild(sheet, "setFieldName").text = "Wetter"
            findChild(sheet, "setFieldAdd").clicked()
            return fake.actions[0]
        }

        fake.choicesJson = FormChoices.json
        compare(add().level, "take")

        // Closed and opened again.
        fake.choicesJson = ""
        fake.choicesJson = FormChoices.json
        compare(add().level, "take")
    }

    function test_a_new_field_goes_with_level_and_kind() {
        const sheet = make(view, config)
        const field = findChild(sheet, "setFieldName")

        field.text = "Wetter"
        findChild(sheet, "setFieldAdd").clicked()

        compare(fake.actions[0], { action: "add_field", level: "take", label: "Wetter", kind: { type: "check" } })
        compare(field.text, "")
    }

    function test_a_lens_is_added_edited_and_removed() {
        const sheet = make(view, config)
        const add = findChild(sheet, "setLensAdd")
        add.text = "50 mm"
        add.accepted()
        compare(fake.actions[0].action, "add_lens")
        compare(fake.actions[0].name, "50 mm")

        const row = findChild(sheet, "setLens_l1")
        const focal = findChild(row, "setLensFocal")
        compare(focal.text, "35")
        focal.text = "40,5"
        focal.editingFinished()
        compare(fake.actions[1], { action: "edit_lens", id: "l1", name: "35 mm", focal_mm: 40.5, optics: "spherical", squeeze: null })

        findChild(row, "setRemoveLens").clicked()
        compare(fake.actions[2].action, "remove_lens")
    }

    function test_a_filter_takes_its_strengths_as_a_list() {
        const sheet = make(view, config)
        const row = findChild(sheet, "setFilter_f1")
        const strengths = findChild(row, "setFilterStrengths")
        compare(strengths.text, "0.3; 0.6")

        strengths.text = "0,3; 0,9 ;"
        strengths.editingFinished()

        compare(fake.actions[0], { action: "edit_filter", id: "f1", name: "ND", strengths: ["0,3", "0,9"] })
    }

    function test_a_deleted_entry_comes_back() {
        const sheet = make(view, config)

        findChild(findChild(sheet, "setGone_l9"), "setRestore").clicked()

        compare(fake.actions[0], { action: "restore", kind: "lens", key: "l9" })
    }

    function test_a_refusal_shows_its_reason() {
        const sheet = make(view, config)
        fake.accept = false

        sheet.send({ action: "add_lens", name: "x" })

        verify(findChild(sheet, "setError").visible)
        compare(findChild(sheet, "setError").text, "Refused")
        compare(fake.status, "")
    }
}
