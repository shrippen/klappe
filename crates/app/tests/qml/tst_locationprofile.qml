import QtQuick
import QtTest
import "FormChoices.js" as FormChoices
import "../../qml"

// The profile of a shooting location (K-61): what "Apply" sends is what the form shows, also
// after the names of the persons or the language have changed.
TestCase {
    id: tc
    name: "LocationProfile"
    width: 600
    height: 700
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property var sent: []
        property string choicesJson: FormChoices.json

        function clearStatus() {}
        function removeLocationAsk(id) { return "" }
        function editLocationProfile(id, name, kind, address, description, contact) {
            sent = [id, name, kind, address, description, contact]
            return true
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    readonly property var hall: ({ id: "saal", name: "Saal", kind: "motive", address: "Weg 1",
                                   description: "Groß.", contact: "jo" })

    Component {
        id: formComponent
        LocationProfile {
            width: 500
            texts: de
            controller: fake
            item: tc.hall
            persons: [{ id: "ali", name: "Ali" }, { id: "jo", name: "Jo" }]
        }
    }

    function init() {
        fake.sent = []
    }

    function make() {
        const form = createTemporaryObject(formComponent, tc)
        verify(form)
        return form
    }

    function test_a_renamed_contact_stays() {
        const form = make()

        form.persons = [{ id: "ali", name: "Ali" }, { id: "jo", name: "Jo Berger" }]

        compare(findChild(form, "contactBox").currentText, "Jo Berger")
        form.submit()
        compare(fake.sent, ["saal", "Saal", "motive", "Weg 1", "Groß.", "jo"])
    }

    function test_another_language_keeps_the_choice() {
        const form = make()

        form.texts = en

        compare(findChild(form, "kindBox").currentIndex, 2)
        form.submit()
        compare(fake.sent.slice(2), ["motive", "Weg 1", "Groß.", "jo"])
    }

    // A chosen person who left the team meanwhile is not sent.
    function test_a_removed_person_is_nobody() {
        const form = make()
        const box = findChild(form, "contactBox")
        box.currentIndex = 1
        box.activated(1)

        form.persons = [{ id: "jo", name: "Jo" }]

        compare(box.currentIndex, 0)
        form.submit()
        compare(fake.sent[5], "")
    }

    // A choice not applied yet stays when a name changes meanwhile.
    function test_an_open_choice_stays() {
        const form = make()
        const box = findChild(form, "contactBox")
        box.currentIndex = 1
        box.activated(1)

        form.persons = [{ id: "ali", name: "Ali Neu" }, { id: "jo", name: "Jo" }]

        form.submit()
        compare(fake.sent[5], "ali")
    }
}
