import QtQuick
import QtTest
import "../../qml"

// FormatChecksForm in the project dialog (K-23): the five ticks, what they show of the
// project's choice and what a change sends the controller.
TestCase {
    id: tc
    name: "FormatChecksForm"
    width: 800
    height: 600
    when: windowShown
    visible: true

    readonly property var keys: ["lowercase_character", "orphan_parenthetical", "double_blank",
                                 "edge_space", "heading_without_time"]

    QtObject {
        id: fake
        property var calls: []
        // The project view takes the choice the controller was given, as the session does.
        property var checks: ({})
        // services/views/output.rs `FormatCheckRow::all`.
        readonly property var rows: [
            { name: "lowercase_character", key: "lowercaseCharacter" },
            { name: "orphan_parenthetical", key: "orphanParenthetical" },
            { name: "double_blank", key: "doubleBlank" },
            { name: "edge_space", key: "edgeSpace" },
            { name: "heading_without_time", key: "headingWithoutTime" }
        ]

        function formatCheckList() { return JSON.stringify(rows) }
        function setFormatCheck(key, on) {
            calls.push([key, on])
            const next = Object.assign({}, checks)
            next[key] = on
            checks = next
            return true
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: formComponent
        FormatChecksForm {
            texts: de
            controller: fake
            checks: fake.checks
        }
    }

    function init() {
        fake.calls = []
        fake.checks = {}
    }

    function make(props) {
        const form = createTemporaryObject(formComponent, tc, props || {})
        verify(form)
        return form
    }

    function test_all_five_are_on_from_the_start() {
        const form = make()

        for (const key of keys) {
            verify(findChild(form, "check_" + key).checked, key)
        }
    }

    function test_it_shows_the_choice_of_the_project() {
        fake.checks = { lowercase_character: true, orphan_parenthetical: true, double_blank: false,
                        edge_space: true, heading_without_time: false }
        const form = make()

        verify(findChild(form, "check_lowercase_character").checked)
        verify(!findChild(form, "check_double_blank").checked)
        verify(!findChild(form, "check_heading_without_time").checked)
    }

    function test_a_tick_sends_its_key_and_the_new_state() {
        const form = make()
        const box = findChild(form, "check_double_blank")

        box.toggle()
        box.toggled()
        box.toggle()
        box.toggled()

        compare(fake.calls, [["double_blank", false], ["double_blank", true]])
        verify(box.checked)
    }

    function test_the_words_are_the_ones_of_the_check_and_follow_the_language() {
        compare(findChild(make(), "check_lowercase_character").text, "Figur in Kleinschrift")
        compare(findChild(make({ texts: en }), "check_edge_space").text, "Blanks at the edge")
    }

    function test_the_five_are_shown_in_this_order_with_their_german_words() {
        const form = make()
        const words = ["Figur in Kleinschrift", "Klammer ohne Figur", "Doppelte Leerzeile",
                       "Leerzeichen am Rand", "Kopf ohne Tageszeit"]
        const found = []

        for (const key of keys) {
            found.push(findChild(form, "check_" + key))
        }
        for (let i = 0; i < keys.length; i++) {
            compare(found[i].text, words[i], keys[i])
            if (i > 0) {
                const a = found[i - 1].mapToItem(form, 0, 0)
                const b = found[i].mapToItem(form, 0, 0)
                verify(b.y > a.y || b.x > a.x, "order at " + keys[i])
            }
        }
    }
}
