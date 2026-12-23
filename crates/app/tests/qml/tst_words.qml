import QtQuick
import QtTest
import "../../qml"

// K-24: the word lists of the project dialog (what a field sends, what a refusal shows) and
// the story days offered under the sheet's field.
TestCase {
    id: tc
    name: "Words"
    width: 800
    height: 700
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property bool accept: true
        property var calls: []
        function addWord(list, word, light) {
            calls.push(["addWord", list, word, light])
            if (!accept) {
                status = "Refused"
            }
            return accept
        }
        function removeWord(list, word) {
            calls.push(["removeWord", list, word])
            return true
        }
        function clearStatus() { status = "" }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: formComponent
        WordsForm {
            width: 700
            texts: de
            controller: fake
            words: ({ prefixes: ["TRAUM"], times: [{ word: "VORABEND", light: "night" }] })
        }
    }

    Component {
        id: dayComponent
        Item {
            width: 300
            height: 300
            property alias popup: popup
            property alias field: field
            property string taken: ""
            TextInput { id: field; width: 100; height: 20 }
            DaySuggest {
                id: popup
                field: field
                texts: de
                days: ["N3", "N1", "Tag 2"]
                onPicked: day => taken = day
            }
        }
    }

    function init() {
        fake.status = ""
        fake.accept = true
        fake.calls = []
    }

    function make() {
        const form = createTemporaryObject(formComponent, tc)
        verify(form)
        waitForRendering(form)
        return form
    }

    function type(input, text) {
        input.forceActiveFocus()
        input.text = text
        keyClick(Qt.Key_Return)
    }

    function test_a_word_goes_to_its_list() {
        const form = make()
        const times = findChild(form, "words_times")
        const input = findChild(times, "input")

        compare(findChild(times, "word").text, "VORABEND · Nacht")
        type(input, "Frühe")

        compare(fake.calls, [["addWord", "times", "Frühe", "day"]])
        compare(input.text, "")
    }

    function test_an_empty_field_sends_nothing() {
        type(findChild(findChild(make(), "words_prefixes"), "input"), "  ")

        compare(fake.calls.length, 0)
    }

    function test_a_refusal_shows_beside_the_list() {
        const prefixes = findChild(make(), "words_prefixes")
        const input = findChild(prefixes, "input")
        fake.accept = false

        type(input, "TRAUM")

        compare(input.text, "TRAUM")
        compare(findChild(prefixes, "error").text, "Refused")
        compare(fake.status, "")
    }

    function test_a_cross_takes_the_word_off() {
        findChild(findChild(make(), "words_prefixes"), "word").removeRequested()

        compare(fake.calls, [["removeWord", "prefixes", "TRAUM"]])
    }

    function test_the_days_follow_what_is_typed() {
        const item = createTemporaryObject(dayComponent, tc)
        item.field.forceActiveFocus()

        tryCompare(item.popup, "visible", true)
        compare(item.popup.options, ["N3", "N1", "Tag 2"])
        verify(!item.popup.take())

        item.field.text = "n"
        compare(item.popup.options, ["N3", "N1"])
        item.popup.move(1)
        item.popup.move(1)
        verify(item.popup.take())
        compare(item.taken, "N1")

        // A day typed in full offers nothing.
        item.field.text = "N3"
        compare(item.popup.options, [])
    }
}
