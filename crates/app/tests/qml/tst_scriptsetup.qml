import QtQuick
import "FormChoices.js" as FormChoices
import QtTest
import "../../qml"

// ScriptSetupForm in the project dialog (DN-05, DB-31, DB-33): what it shows of the setup and
// what each change sends the controller: always the whole setup.
TestCase {
    id: tc
    name: "ScriptSetupForm"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property string choicesJson: FormChoices.json
        property var calls: []
        // The project view takes the setup the controller was given, as the session does.
        property var script: ({ language: "de", words: "local", paper: "a4", contd_after_action: false, line_slack: "off",
                               scene_numbering: "locked", first_scene: 1, scene_continued: "on", locked_pages: false })

        function setScriptSetup(language, words, paper, contd, slack, numbering, first, continued) {
            calls.push([language, words, paper, contd, slack, numbering, first, continued])
            script = { language: language, words: words, paper: paper, contd_after_action: contd === "on", line_slack: slack,
                       scene_numbering: numbering, first_scene: first,
                       scene_continued: continued, locked_pages: script.locked_pages }
            return true
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: formComponent
        ScriptSetupForm {
            texts: de
            controller: fake
            script: fake.script
            papers: [{ id: "a4", label: "A4" }, { id: "letter", label: "Letter" }]
        }
    }

    function init() {
        fake.calls = []
        fake.script = { language: "de", words: "local", paper: "a4", contd_after_action: false, line_slack: "off",
                        scene_numbering: "locked", first_scene: 1, scene_continued: "on", locked_pages: false }
    }

    function make(props) {
        const form = createTemporaryObject(formComponent, tc, props || {})
        verify(form)
        return form
    }

    function test_it_shows_the_setup() {
        fake.script = { language: "en", words: "local", paper: "letter", contd_after_action: true, line_slack: "off",
                        scene_numbering: "automatic", first_scene: 5 }
        const form = make()

        compare(findChild(form, "languageBox").currentIndex, 1)
        compare(findChild(form, "paperBox").currentIndex, 1)
        verify(findChild(form, "contdSwitch").checked)
        compare(findChild(form, "sceneNumberingBox").currentIndex, 0)
        compare(findChild(form, "firstScene").value, 5)
    }

    function test_each_change_sends_the_whole_setup() {
        const form = make()

        findChild(form, "paperBox").activated(1)
        findChild(form, "wordsBox").activated(1)
        findChild(form, "languageBox").activated(1)

        compare(fake.calls, [
            ["de", "local", "letter", "off", "off", "locked", 1, "on"],
            ["de", "international", "letter", "off", "off", "locked", 1, "on"],
            ["en", "international", "letter", "off", "off", "locked", 1, "on"]
        ])
    }

    function test_contd_after_action_is_a_switch() {
        const form = make()
        const box = findChild(form, "contdSwitch")

        box.toggle()
        box.toggled()

        compare(fake.calls, [["de", "local", "a4", "on", "off", "locked", 1, "on"]])
    }

    // Off at the start; a toggle sends "on" and the form follows the setup it gets back.
    function test_line_slack_is_a_switch() {
        const form = make()
        const box = findChild(form, "slackSwitch")
        verify(!box.checked)

        box.toggle()
        box.toggled()

        compare(fake.calls, [["de", "local", "a4", "off", "on", "locked", 1, "on"]])
        verify(box.checked)
    }

    // The words are German ones: only a German project chooses.
    function test_the_words_are_for_german_projects() {
        const form = make()
        verify(findChild(form, "wordsBox").enabled)

        fake.script = { language: "en", words: "local", paper: "a4", contd_after_action: false, line_slack: "off",
                        scene_numbering: "locked", first_scene: 1, scene_continued: "on", locked_pages: false }
        verify(!findChild(form, "wordsBox").enabled)
    }

    // The first number counts only while Klappe numbers.
    function test_the_first_number_is_for_automatic_numbers() {
        const form = make()
        const first = findChild(form, "firstScene")
        verify(!first.enabled)

        findChild(form, "sceneNumberingBox").activated(0)
        verify(first.enabled)
        first.value = 12
        first.valueModified()

        compare(fake.calls, [
            ["de", "local", "a4", "off", "off", "automatic", 1, "on"],
            ["de", "local", "a4", "off", "off", "automatic", 12, "on"]
        ])
    }

    // K-40: on at the start; the hint only shows where pages are locked.
    function test_scene_continuations_are_a_switch() {
        const form = make()
        const box = findChild(form, "continuedSwitch")
        verify(box.checked)
        verify(!findChild(form, "continuedHint").visible)

        box.toggle()
        box.toggled()

        compare(fake.calls, [["de", "local", "a4", "off", "off", "locked", 1, "off"]])
        verify(!box.checked)

        fake.script = Object.assign({}, fake.script, { locked_pages: true })
        verify(findChild(form, "continuedHint").visible)
    }

    function test_it_is_english_too() {
        const form = make({ texts: en })

        compare(findChild(form, "contdSwitch").text, "(CONT'D) also after action")
    }
}
