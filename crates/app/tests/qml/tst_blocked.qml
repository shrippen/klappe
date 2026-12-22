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

    // The keyboard's way to a span: the button, then the fields.
    function test_a_span_is_typed_into_the_fields() {
        const pane = make()
        const add = findChild(pane, "addTime")
        add.forceActiveFocus()
        keyClick(Qt.Key_Space)
        const form = dialog(pane)
        const type = (name, text) => {
            const field = findChild(form, name)
            field.forceActiveFocus()
            keyClick(Qt.Key_A, Qt.ControlModifier)
            for (const letter of text) {
                keyClick(letter)
            }
            keyClick(Qt.Key_Return)
        }

        type("fromField", "12.03.2027")
        type("toField", "18.03.2027")
        type("startField", "9:00")
        type("endField", "13:30")
        form.accept()

        compare(fake.edits.length, 1)
        compare(fake.edits[0].AddBlocked.blocked, {
            from: "2027-03-12", to: "2027-03-18", start: "09:00", end: "13:30", title: "" })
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
}
