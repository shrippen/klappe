import QtQuick
import "FormChoices.js" as FormChoices
import QtTest
import "../../qml"

// The forms on EditorPane: what is typed stays while the project changes elsewhere; the fields
// follow the stored values after Apply and undo, and nothing goes over to another entry.
TestCase {
    id: tc
    name: "FormKeep"
    width: 600
    height: 1400
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property string choicesJson: FormChoices.json
        property string projectJson: "{}"

        signal projectOpened()

        function clearStatus() {}
        function sameFigureName(a, b) { return a === b }
        function samePlaceName(a, b) { return a === b }
        function placeEditOk(id, name, variants) { return true }
        function sceneChanges(id, n, h) { return "[]" }
        function characterChanges(id, n, a) { return "[]" }
        function removeLocationAsk(id) { return "" }
        function personsFor(category) { return JSON.stringify(tc.people) }
        function editPerson() { return true }
        function editCharacter() { return true }
        function editElement() { return true }
        function editLocation() { return true }
        function editLocationProfile() { return true }
        function editPlace() { return true }
        function editPlaceInBook() { return true }
        function editScene() { return true }
        function editLook() { return true }
    }

    TestTexts { id: de; language: "de" }

    readonly property var people: [{ id: "ali", name: "Ali" }, { id: "jo", name: "Jo" }]
    readonly property var rooms: [{ id: "hof", name: "Burghof" }, { id: "saal", name: "Sängersaal" }]
    readonly property var categories: ["costume", "prop"]

    Component { id: person; PersonEditor { width: 500; texts: de; controller: fake; departments: ["camera"] } }
    Component { id: character; CharacterEditor { width: 500; texts: de; controller: fake } }
    Component {
        id: element
        ElementEditor {
            width: 500; texts: de; controller: fake
            categories: tc.categories
            statuses: ["open", "ready"]
        }
    }
    Component { id: location; LocationEditor { width: 500; texts: de; controller: fake } }
    Component { id: profile; LocationProfile { width: 500; texts: de; controller: fake; persons: tc.people } }
    Component { id: place; PlaceEditor { width: 500; texts: de; controller: fake; locations: tc.rooms } }
    Component { id: scene; SceneEditor { width: 500; texts: de; controller: fake; locations: tc.rooms } }
    Component { id: look; LookEditor { width: 500; texts: de; controller: fake } }

    // Two entries per form and the field typed into; `key` is what the field shows.
    readonly property var cases: [
        { tag: "person", form: person, field: "phoneField", key: "phone",
          a: { id: "p1", name: "Jo", department: "camera", function: "", agency: "", phone: "0301", mail: "", address: "" },
          b: { id: "p2", name: "Lena", department: null, function: "", agency: "", phone: "", mail: "", address: "" } },
        { tag: "character", form: character, field: "nameField", key: "name",
          a: { id: "c1", name: "Anna", short: "A", color: "purple", group: 0, size: null, aliases: [] },
          b: { id: "c2", name: "Bert", short: "B", color: "blue", group: 0, size: null, aliases: [] } },
        { tag: "element", form: element, field: "descriptionField", key: "description",
          a: { id: "e1", category: "prop", name: "Brief", description: "alt", status: "open", responsible: null, scenes: [] },
          b: { id: "e2", category: "costume", name: "Kleid", description: "", status: "ready", responsible: null, scenes: [] } },
        { tag: "look", form: look, field: "nameField", key: "name",
          a: { id: "l1", name: "Nass", character: "c1", elements: [], scenes: [] },
          b: { id: "l2", name: "Trocken", character: "c1", elements: [], scenes: [] } },
        { tag: "location", form: location, field: "nameField", key: "name",
          a: { id: "hof", name: "Burghof", width: 30, depth: 20, height: 3, places: [] },
          b: { id: "saal", name: "Saal", width: 20, depth: 13, height: 2.6, places: [] } },
        { tag: "profile", form: profile, field: "addressField", key: "address",
          a: { id: "hof", name: "Burghof", kind: "motive", address: "Weg 1", description: "", contact: "jo" },
          b: { id: "saal", name: "Saal", kind: "", address: "", description: "", contact: "" } },
        { tag: "place", form: place, field: "nameField", key: "name",
          a: { id: "s1", name: "Saal", group: "", derived_group: "Saal", variants: [], location: "saal", headings: 1, scenes: [] },
          b: { id: "s2", name: "Burg", group: "", derived_group: "Burg", variants: [], location: "", headings: 0, scenes: [] } },
        { tag: "scene", form: scene, field: "headingField", key: "heading",
          a: { id: "m1", number: "12", ownNumber: "12", heading: "INT. SAAL", place: "", location: "", ownLocation: false },
          b: { id: "m2", number: "13", ownNumber: "13", heading: "EXT. HOF", place: "", location: "", ownLocation: false } }
    ]

    // A copy of each case: a test adds its own fields.
    function forms() {
        return cases.map(c => Object.assign({}, c))
    }

    function copy(value) {
        return JSON.parse(JSON.stringify(value))
    }

    function make(data) {
        const form = createTemporaryObject(data.form, tc)
        verify(form)
        form.item = copy(data.a)
        return form
    }

    function type(form, data) {
        findChild(form, data.field).text = "getippt"
    }

    function shown(form, data) {
        return findChild(form, data.field).text
    }

    // The project changed elsewhere: the same values come as a new object, the lists too.
    function changeElsewhere(form, data) {
        if (data.form === element) {
            form.categories = copy(tc.categories)
        }
        if (form.locations !== undefined) {
            form.locations = copy(tc.rooms)
        }
        if (form.persons !== undefined) {
            form.persons = copy(tc.people)
        }
        fake.projectJson = "{\"at\":" + Date.now() + "}"
        form.item = copy(data.a)
    }

    function test_typed_stays_data() { return forms() }

    function test_typed_stays(data) {
        const form = make(data)
        type(form, data)

        changeElsewhere(form, data)

        compare(shown(form, data), "getippt")
    }

    // A scene put before one without a number: the shown number moves on, the entry is the same.
    function test_typed_stays_when_a_counted_number_moves() {
        const data = forms().find(f => f.tag === "scene")
        data.a = Object.assign({}, data.a, { ownNumber: "" })
        const form = make(data)
        type(form, data)
        const moved = copy(data.a)
        moved.number = "14"

        form.item = moved

        compare(shown(form, data), "getippt")
    }

    function test_apply_shows_the_stored_value_data() { return forms() }

    // The session may keep less than was typed (blanks): the field shows what is stored.
    function test_apply_shows_the_stored_value(data) {
        const form = make(data)
        type(form, data)

        form.apply()

        compare(shown(form, data), data.a[data.key])
    }

    function test_the_field_follows_the_entry_data() { return forms() }

    // A change of this entry (the assistant), then undo.
    function test_the_field_follows_the_entry(data) {
        const form = make(data)
        type(form, data)
        const changed = copy(data.a)
        changed[data.key] = "neu"

        form.item = changed
        compare(shown(form, data), "neu")

        form.item = copy(data.a)
        compare(shown(form, data), data.a[data.key])
    }

    function test_another_entry_takes_nothing_over_data() { return forms() }

    function test_another_entry_takes_nothing_over(data) {
        const form = make(data)
        type(form, data)

        form.item = copy(data.b)

        compare(shown(form, data), data.b[data.key])
    }

    // Twins differ by their id only.
    function test_an_entry_with_the_same_values_takes_nothing_over_data() { return forms() }

    function test_an_entry_with_the_same_values_takes_nothing_over(data) {
        const form = make(data)
        type(form, data)
        const twin = copy(data.a)
        twin.id = "twin"

        form.item = twin

        compare(shown(form, data), data.a[data.key])
    }

    // A choice not applied yet stays too, also when the list is made anew.
    function test_a_chosen_box_stays_data() {
        const all = forms()
        const by = tag => all.find(f => f.tag === tag)
        return [
            Object.assign(by("element"), { tag: "category", box: "categoryBox", index: 0 }),
            Object.assign(forms().find(f => f.tag === "element"), { tag: "responsible", box: "responsibleBox", index: 2 }),
            Object.assign(by("place"), { tag: "place location", box: "locationBox", index: 1 }),
            Object.assign(by("scene"), { tag: "scene location", box: "locationBox", index: 2 })
        ]
    }

    function test_a_chosen_box_stays(data) {
        const form = make(data)
        const box = findChild(form, data.box)
        box.currentIndex = data.index
        box.activated(data.index)

        changeElsewhere(form, data)

        compare(box.currentIndex, data.index)
    }

    // The new form keeps what is typed until it is opened again.
    function test_a_new_entry_keeps_what_is_typed() {
        const form = createTemporaryObject(element, tc)
        const box = findChild(form, "categoryBox")
        findChild(form, "nameField").text = "Hut"
        box.currentIndex = 1
        box.activated(1)

        form.categories = copy(tc.categories)

        compare(findChild(form, "nameField").text, "Hut")
        compare(box.currentIndex, 1)
    }
    function test_another_project_takes_nothing_over_data() { return forms() }

    // A copied project folder has the same ids and values. The bridge says that a project was
    // opened before it sends its lists.
    function test_another_project_takes_nothing_over(data) {
        const form = make(data)
        type(form, data)

        fake.projectOpened()
        changeElsewhere(form, data)

        tryCompare(findChild(form, data.field), "text", data.a[data.key])
    }

    function test_a_new_entry_does_not_go_to_another_project() {
        const form = createTemporaryObject(element, tc)
        findChild(form, "nameField").text = "Hut"

        fake.projectOpened()

        tryCompare(findChild(form, "nameField"), "text", "")
    }
}
