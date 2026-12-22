import QtQuick
import QtTest
import "../../qml"

// N-51: the blocked times of one person: the marked days, the list, and what the calendar, the
// dialog's fields and the buttons send.
TestCase {
    id: tc
    name: "Blocked"
    width: 800
    height: 900
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property var edits: []

        function clearStatus() { status = "" }
        function editBlocked(edit) {
            edits = edits.concat([JSON.parse(edit)])
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: paneComponent
        BlockedPane {
            width: 600
            texts: de
            controller: fake
            kind: "Person"
            ownerId: "p1"
            times: [{ from: "2027-03-30", to: "2027-04-02", title: "Theater" },
                    { from: "2027-04-10", to: "2027-04-10", start: "10:00", end: "12:00" }]
        }
    }

    function init() {
        fake.edits = []
    }

    // March 2027, which begins on a Monday.
    function make() {
        const pane = createTemporaryObject(paneComponent, tc)
        verify(pane)
        pane.year = 2027
        pane.month = 3
        waitForRendering(pane)
        return pane
    }

    function cell(pane, day) {
        const item = findChild(findChild(pane, "blockedGrid"), "calendarCell" + (day - 1))
        verify(item)
        return item
    }

    function dialog(pane) {
        const found = findChild(pane, "blockedDialog")
        tryCompare(found, "opened", true)
        return found
    }

    function day(field) {
        return Qt.formatDate(field.date, "yyyy-MM-dd")
    }

    function test_the_month_marks_the_blocked_days() {
        const pane = make()

        compare(pane.blockedDays, [30, 31])
        compare(findChild(pane, "monthName").text, "März 2027")
        mouseClick(findChild(pane, "nextMonth"))
        compare(pane.blockedDays, [1, 2, 10])
    }

    function test_the_list_names_range_hours_and_title() {
        const pane = make()

        compare(findChild(findChild(pane, "blocked.0"), "label").text, "30.03.2027 – 02.04.2027 · Theater")
        compare(findChild(findChild(pane, "blocked.1"), "label").text, "10.04.2027 · 10:00–12:00")
        verify(!findChild(pane, "noTimes").visible)
    }

    function test_a_click_on_a_free_day_begins_there() {
        const pane = make()

        mouseClick(cell(pane, 15))
        const form = dialog(pane)
        compare(day(findChild(form, "fromField")), "2027-03-15")
        compare(day(findChild(form, "toField")), "2027-03-15")
        findChild(form, "titleField").text = "Führung"
        form.accept()

        compare(fake.edits, [{ AddBlocked: { owner: { Person: "p1" }, blocked: {
            from: "2027-03-15", to: "2027-03-15", start: null, end: null, title: "Führung" } } }])
    }

    function test_a_click_on_a_blocked_day_begins_nothing() {
        const pane = make()

        mouseClick(cell(pane, 30))

        verify(!findChild(pane, "blockedDialog").visible)
    }

    function test_a_span_given_backwards_is_put_in_order() {
        const pane = make()

        pane.begin("2027-03-18", "2027-03-12")

        const form = dialog(pane)
        compare(day(findChild(form, "fromField")), "2027-03-12")
        compare(day(findChild(form, "toField")), "2027-03-18")
    }

    function type(form, name, text) {
        const field = findChild(form, name)
        field.forceActiveFocus()
        keyClick(Qt.Key_A, Qt.ControlModifier)
        for (const letter of text) {
            keyClick(letter)
        }
        keyClick(Qt.Key_Return)
    }

    // The keyboard's way to a span: the button, then the fields.
    function test_a_span_is_typed_into_the_fields() {
        const pane = make()
        const add = findChild(pane, "addTime")
        add.forceActiveFocus()
        keyClick(Qt.Key_Space)
        const form = dialog(pane)

        type(form, "fromField", "12.03.2027")
        type(form, "toField", "18.03.2027")
        type(form, "startField", "9:00")
        type(form, "endField", "13:30")
        form.accept()

        compare(fake.edits.length, 1)
        compare(fake.edits[0].AddBlocked.blocked, {
            from: "2027-03-12", to: "2027-03-18", start: "09:00", end: "13:30", title: "" })
    }

    // 31 February, 24 o'clock: the field keeps its old value, so nothing may be sent.
    function test_an_unreadable_field_sends_nothing_data() {
        return [{ tag: "day", field: "toField", text: "31.02.2027" },
                { tag: "hour", field: "endField", text: "24:00" },
                { tag: "first hour", field: "startField", text: "10-12" }]
    }

    function test_an_unreadable_field_sends_nothing(row) {
        const pane = make()
        pane.begin("2027-03-12", "2027-03-12")
        const form = dialog(pane)

        type(form, row.field, row.text)
        form.accept()

        compare(fake.edits, [])
        tryCompare(form, "opened", true)
        verify(findChild(form, "error").visible)
        compare(findChild(form, "error").text, de.t("form.unreadable"))

        // The next entry starts clean.
        form.reject()
        tryCompare(form, "visible", false)
        pane.begin("2027-05-01", "2027-05-01")
        tryCompare(form, "opened", true)
        verify(!findChild(form, "error").visible)
        verify(!findChild(form, row.field).invalid)
        form.accept()
        compare(fake.edits.length, 1)
        compare(fake.edits[0].AddBlocked.blocked, {
            from: "2027-05-01", to: "2027-05-01", start: null, end: null, title: "" })
    }

    function test_change_and_remove_name_the_entry() {
        const pane = make()

        mouseClick(findChild(findChild(pane, "blocked.1"), "change"))
        const form = dialog(pane)
        compare(findChild(form, "startField").hour, 10)
        form.accept()
        mouseClick(findChild(findChild(pane, "blocked.0"), "removeTime"))

        compare(fake.edits[0].ChangeBlocked.index, 1)
        compare(fake.edits[0].ChangeBlocked.blocked.end, "12:00")
        compare(fake.edits[1], { RemoveBlocked: { owner: { Person: "p1" }, index: 0 } })
    }

    // The assistant or another device can change the list while the dialog is open.
    function test_a_changed_list_does_not_mix_up_the_entries() {
        const pane = make()
        const second = pane.times[1]
        pane.change(1)
        const form = dialog(pane)

        pane.times = [{ from: "2027-03-01", to: "2027-03-01" }].concat(pane.times)
        form.accept()

        compare(fake.edits.length, 1)
        compare(fake.edits[0].ChangeBlocked.index, 2)
        compare(fake.edits[0].ChangeBlocked.blocked.from, second.from)
    }

    // Deleted elsewhere: what the dialog holds is not lost and replaces nothing.
    function test_an_entry_gone_meanwhile_is_added() {
        const pane = make()
        pane.change(1)
        const form = dialog(pane)

        pane.times = pane.times.slice(0, 1)
        form.accept()

        compare(fake.edits.length, 1)
        verify(fake.edits[0].AddBlocked, JSON.stringify(fake.edits[0]))
        compare(fake.edits[0].AddBlocked.blocked.from, "2027-04-10")
    }

    // The dialog belongs to the person it was opened for.
    function test_another_person_shown_does_not_get_the_entry() {
        const pane = make()
        mouseClick(cell(pane, 15))
        const form = dialog(pane)

        pane.ownerId = "p2"
        form.accept()

        compare(fake.edits[0].AddBlocked.owner, { Person: "p1" })
    }

    function test_the_clock_speaks_the_language() {
        const pane = make()

        for (const name of ["startField", "endField"]) {
            const field = findChild(findChild(pane, "blockedDialog"), name)
            compare(field.hourText, "Stunde")
            compare(field.minuteText, "Minute")
        }
    }
}
