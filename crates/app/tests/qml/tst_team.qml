import QtQuick
import QtTest
import "../../qml"

// D-26: the team module. The persons by department with a filter, the person form (new, change
// with contact, delete after asking) and the empty states.
TestCase {
    id: tc
    name: "Team"
    width: 1200
    height: 800
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property var calls: []
        readonly property string fixture: JSON.stringify({
            departments: ["direction", "camera", "props", "cast"],
            agencies: [{ id: "a1", name: "Agentur Eins", contact_person: "Kim", mail: "a@example.org" }],
            lists: [{ id: "l1", name: "Cast", persons: ["p2"], agencies: [], addresses: "" },
                    { id: "l2", name: "Kamera", persons: ["p1"], agencies: ["a1"],
                      addresses: "jo@example.org, a@example.org" }],
            persons: [
                { id: "p4", name: "Amy Gold", department: "camera", function: "", agency: "",
                  phone: "", mail: "", address: "" },
                { id: "p1", name: "Jo Berg", department: "camera", function: "Kamera", agency: "",
                  phone: "0301", mail: "jo@example.org", address: "Hauptstr. 1" },
                { id: "p2", name: "Lena Weber", department: "cast", function: "", agency: "Agentur Eins",
                  phone: "", mail: "", address: "" },
                { id: "p3", name: "Ole Blau", department: null, function: "", agency: "",
                  phone: "", mail: "", address: "" }
            ]
        })
        property string projectJson: fixture

        function call(name, args) {
            calls.push([name].concat(args))
            return true
        }
        function clearStatus() { status = "" }
        function addPerson(n, d) { call("addPerson", [n, d]); return "p9" }
        function editPerson(i, n, d, f, a, p, m, ad, more) { return call("editPerson", [i, n, d, f, a, p, m, ad, more]) }
        function editAgency(i, n, c, p, m) { return call("editAgency", [i, n, c, p, m]) }
        function addAgency(n) { call("addAgency", [n]); return "a9" }
        function setListMembers(i, p, a) { return call("setListMembers", [i, p, a]) }
        function removePerson(i) { return call("removePerson", [i]) }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        TeamView { texts: de; controller: fake; width: 1200; height: 700 }
    }

    function init() {
        fake.calls = []
        fake.projectJson = fake.fixture
    }

    function view() {
        const v = createTemporaryObject(viewComponent, tc)
        verify(v)
        waitForRendering(v)
        return v
    }

    function pick(v, id) {
        const rows = findChild(v, "personRows")
        tryVerify(() => findChild(rows, "person." + id) !== null)
        findChild(rows, "person." + id).clicked()
        return findChild(v, "personForm")
    }

    function test_the_persons_show_in_the_order_the_session_gives() {
        const v = view()

        compare(findChild(v, "personList").rows.map(r => r.person.id), ["p4", "p1", "p2", "p3"])
        compare(findChild(v, "personList").rows.map(r => r.group), ["camera", "camera", "cast", ""])
    }

    function test_the_filter_narrows_to_one_department() {
        const v = view()
        const box = findChild(v, "departmentFilter")

        compare(box.model, ["Alle", "Regie", "Kamera", "Requisite", "Darsteller"])
        box.activated(3)

        compare(findChild(v, "personList").rows.map(r => r.person.id), [])
        box.activated(4)
        compare(findChild(v, "personList").rows.map(r => r.person.id), ["p2"])
        box.activated(0)
        compare(findChild(v, "personList").rows.length, 4)
    }

    function test_without_persons_the_list_says_so() {
        const project = JSON.parse(fake.fixture)
        project.persons = []
        fake.projectJson = JSON.stringify(project)
        const v = view()

        verify(findChild(v, "noPersons").visible)
    }

    function test_without_a_chosen_person_the_form_says_what_to_do() {
        const v = view()

        verify(findChild(v, "personHint").visible)
        compare(findChild(v, "personHint").title, "Wähle links eine Person oder lege mit „Neu …“ eine an.")
        verify(!findChild(v, "personForm").visible)

        pick(v, "p1")
        verify(!findChild(v, "personHint").visible)
    }

    function test_a_person_shows_in_the_form() {
        const v = view()
        const form = pick(v, "p1")

        compare(findChild(form, "nameField").text, "Jo Berg")
        compare(findChild(form, "departmentBox").currentIndex, 2)
        compare(findChild(form, "functionField").text, "Kamera")
        compare(findChild(form, "phoneField").text, "0301")
        compare(findChild(form, "mailField").text, "jo@example.org")
        compare(findChild(form, "addressField").text, "Hauptstr. 1")

        compare(findChild(pick(v, "p3"), "departmentBox").currentIndex, 0)
    }

    function test_apply_sends_the_person_and_the_contact_as_one_edit() {
        const v = view()
        const form = pick(v, "p1")

        findChild(form, "nameField").text = "Jo Berger"
        findChild(form, "departmentBox").currentIndex = 4
        findChild(form, "mailField").text = "jo@kamera.example"
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPerson", "p1", "Jo Berger", "cast", "Kamera", "",
                              "0301", "jo@kamera.example", "Hauptstr. 1", ""]])
    }

    function test_the_contact_alone_is_sent_with_the_person_as_it_is() {
        const v = view()
        const form = pick(v, "p1")

        findChild(form, "phoneField").text = "0302"
        findChild(form, "apply").clicked()

        compare(fake.calls, [["editPerson", "p1", "Jo Berg", "camera", "Kamera", "",
                              "0302", "jo@example.org", "Hauptstr. 1", ""]])
    }

    function test_nothing_is_sent_when_nothing_changed() {
        const v = view()
        const form = pick(v, "p1")

        findChild(form, "apply").clicked()

        compare(fake.calls.length, 0)
    }

    function test_no_department_is_sent_as_empty() {
        const v = view()
        const form = pick(v, "p1")

        findChild(form, "departmentBox").currentIndex = 0
        findChild(form, "apply").clicked()

        compare(fake.calls[0].slice(0, 6), ["editPerson", "p1", "Jo Berg", "", "Kamera", ""])
    }

    function test_a_person_is_deleted_after_asking_and_the_question_names_the_losses() {
        const v = view()
        const form = pick(v, "p2")

        findChild(form, "remove").clicked()
        compare(fake.calls.length, 0)
        verify(findChild(form, "removeAsk").visible)
        verify(findChild(form, "removeAsk").text.includes("Besetzungen, Verantwortlichkeiten und Ansprechpartner"))
        findChild(form, "confirmRemove").clicked()

        compare(fake.calls, [["removePerson", "p2"]])
    }

    function test_new_makes_a_person_with_a_department() {
        const v = view()

        findChild(v, "newPerson").clicked()
        const form = findChild(v, "personForm")
        compare(form.title, "Neue Person")
        verify(!findChild(form, "remove").visible)
        verify(!findChild(form, "phoneField").visible)

        findChild(form, "nameField").text = "Eva Grün"
        findChild(form, "departmentBox").currentIndex = 3
        findChild(form, "apply").clicked()

        compare(fake.calls, [["addPerson", "Eva Grün", "props"]])
        compare(v.personId, "p9")
        verify(!v.creating)
    }

    // A blocked time added below changes the person's row; what is typed above stays.
    function test_a_blocked_time_keeps_what_is_typed() {
        const v = view()
        const form = pick(v, "p1")
        findChild(form, "nameField").text = "Jo Berger"
        findChild(form, "departmentBox").currentIndex = 4
        findChild(form, "departmentBox").activated(4)

        const changed = JSON.parse(fake.projectJson)
        changed.persons[1].blocked = [{ from: "2027-03-15", to: "2027-03-15" }]
        fake.projectJson = JSON.stringify(changed)

        compare(findChild(form, "nameField").text, "Jo Berger")
        compare(findChild(form, "departmentBox").currentText, "Darsteller")
        verify(findChild(v, "personBlocked").visible)
    }

    // N-52: folded away, and sent only when something in it changed.
    function test_the_details_are_folded_and_sent_when_typed() {
        const v = view()
        const form = pick(v, "p1")
        const fields = findChild(form, "moreFields")

        verify(!fields.visible)
        findChild(form, "moreButton").clicked()
        verify(fields.visible)
        verify(findChild(form, "confidentialHint").visible)
        findChild(form, "team.vegan").clicked()
        compare(findChild(form, "dietField").text, "vegan")
        findChild(form, "apply").clicked()

        compare(JSON.parse(fake.calls[0][9]).diet, "vegan")
    }

    // N-54: one of the list, or a new name.
    function test_the_agency_is_picked_or_made() {
        const v = view()
        const form = pick(v, "p1")
        const box = findChild(form, "agencyBox")

        compare(box.model, ["Keine Agentur", "Agentur Eins"])
        box.newEntered("Nordlicht")
        compare(box.currentText, "Nordlicht")
        findChild(form, "apply").clicked()
        compare(fake.calls[0][5], "Nordlicht")
        box.activated(1)
        findChild(form, "apply").clicked()
        compare(fake.calls[1][5], "Agentur Eins")
    }

    function test_an_agency_is_changed_and_made() {
        const v = view()
        const agencies = findChild(v, "agencyView")
        findChild(v, "teamTabs").currentIndex = 1
        tryVerify(() => findChild(agencies, "agency.a1") !== null)

        findChild(agencies, "agency.a1").clicked()
        const form = findChild(agencies, "agencyForm")
        compare(findChild(form, "contactPersonField").text, "Kim")
        findChild(form, "agencyPhoneField").text = "030"
        findChild(form, "apply").clicked()
        compare(fake.calls[0], ["editAgency", "a1", "Agentur Eins", "Kim", "030", "a@example.org"])

        findChild(agencies, "newEntry").clicked()
        findChild(form, "agencyNameField").text = "Zwei"
        findChild(form, "apply").clicked()
        compare(fake.calls[1], ["addAgency", "Zwei"])
        compare(agencies.agencyId, "a9")
    }

    function test_a_list_ticks_members_and_copies_addresses() {
        const v = view()
        const mailing = findChild(v, "mailingView")
        findChild(v, "teamTabs").currentIndex = 2
        tryVerify(() => findChild(mailing, "list.l1") !== null)

        findChild(mailing, "list.l1").clicked()
        verify(!findChild(mailing, "copyAddresses").enabled)
        compare(findChild(mailing, "member.p2").checked, true)
        mouseClick(findChild(mailing, "member.a1"))
        compare(fake.calls, [["setListMembers", "l1", '["p2"]', '["a1"]']])

        findChild(mailing, "list.l2").clicked()
        findChild(mailing, "copyAddresses").clicked()
        compare(findChild(mailing, "listClipboard").text, "jo@example.org, a@example.org")
        verify(findChild(mailing, "copyNote").visible)
    }

    // A typed agency is taken with Tab and with Apply, as Enter takes it; Escape drops it.
    function type_agency(v, text) {
        const form = pick(v, "p1")
        const box = findChild(form, "agencyBox")
        box.forceActiveFocus()
        for (const c of text) {
            keyClick(c)
        }
        return form
    }

    function test_a_typed_agency_is_kept_on_tab() {
        const form = type_agency(view(), "Zwei")

        keyClick(Qt.Key_Tab)
        findChild(form, "apply").clicked()

        compare(fake.calls.length, 1)
        compare(fake.calls[0][5], "Zwei")
    }

    function test_a_typed_agency_is_taken_by_apply() {
        const form = type_agency(view(), "eins")

        findChild(form, "apply").clicked()

        compare(fake.calls.length, 1)
        compare(fake.calls[0][5], "Agentur Eins")
    }

    function test_escape_drops_a_typed_agency() {
        const form = type_agency(view(), "Zwei")

        keyClick(Qt.Key_Escape)
        keyClick(Qt.Key_Tab)
        findChild(form, "apply").clicked()

        compare(fake.calls.length, 0)
    }

    function test_the_details_fold_for_another_person() {
        const v = view()
        const form = pick(v, "p1")
        findChild(form, "moreButton").clicked()

        pick(v, "p2")

        verify(!findChild(form, "moreFields").visible)
    }

    // Tab takes the marked row, as Enter does: here "new", below the partial match.
    function test_tab_takes_the_marked_new_row() {
        const form = type_agency(view(), "Eins")

        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Tab)
        findChild(form, "apply").clicked()

        compare(fake.calls[0][5], "Eins")
    }

    function test_tab_takes_the_marked_agency() {
        const form = type_agency(view(), "Agent")

        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Tab)
        findChild(form, "apply").clicked()

        compare(fake.calls[0][5], "Agentur Eins")
    }

    // Without a marked row only an exact name is an agency of the list; other text stays.
    function test_tab_without_a_marked_row_data() {
        return [{ typed: "Agent", sent: "Agent" }, { typed: "agentur eins", sent: "Agentur Eins" }]
    }

    function test_tab_without_a_marked_row(row) {
        const form = type_agency(view(), row.typed)
        const box = findChild(form, "agencyBox")
        const popup = findChild(box, "popup")
        popup.close()
        tryVerify(() => !popup.visible)

        keyClick(Qt.Key_Tab)

        compare(box.currentText, row.sent)
        findChild(form, "apply").clicked()
        compare(fake.calls[0][5], row.sent)
    }
}
