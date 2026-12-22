import QtQuick
import QtQuick.Layouts
import Kante
import "ChoiceData.js" as ChoiceData

// K-61: the profile of one shooting location. Without an `item` the form makes a new one from
// its name; the rest is changed afterwards. Size and room height are the project dialog's.
EditorPane {
    id: form

    /// The persons of the team, for the contact.
    property var persons: []

    // The kinds the model names; "" is not set.
    readonly property var kinds: [""].concat(ChoiceData.of(controller.choicesJson).locationKind)
    /// The person ids of the contact box, "" for nobody first.
    readonly property var contacts: [""].concat(persons.map(p => p.id))
    /// What the two boxes stand for. A box falls back to its first entry when its texts change
    /// (another language, a person renamed), so the choice is kept here.
    property string chosenKind: ""
    property string chosenContact: ""
    // What the fields were filled from: a change elsewhere (a photo) keeps what is typed.
    property string loadedFrom: ""

    title: texts.t(item ? "locations.profile" : "locations.new")
    applyText: texts.t(item ? "form.apply" : "form.add")
    canApply: nameField.text.trim() !== ""
    removeQuestion: item ? question(asking) : ""

    // `asking` is a parameter so the binding asks again when the question opens.
    function question(asking) {
        return controller.removeLocationAsk(item.id)
    }

    function stored() {
        return item ? [item.id, item.name, item.kind || "", item.address, item.description, item.contact] : []
    }

    function load() {
        const next = JSON.stringify(stored())
        if (next === loadedFrom) {
            return
        }
        loadedFrom = next
        nameField.text = item ? item.name : ""
        chosenKind = item && item.kind ? item.kind : ""
        addressField.text = item ? item.address : ""
        descriptionField.text = item ? item.description : ""
        chosenContact = item ? item.contact : ""
        showChoices()
    }

    // By `persons`, not `contacts`: the box's texts change before that binding does.
    function showChoices() {
        kindBox.currentIndex = Math.max(0, kinds.indexOf(chosenKind))
        contactBox.currentIndex = 1 + persons.findIndex(p => p.id === chosenContact)
    }

    onItemChanged: load()

    // One edit for the whole profile: one undo step.
    submit: function () {
        if (!item) {
            return controller.addNamedLocation(nameField.text)
        }
        return controller.editLocationProfile(item.id, nameField.text, kinds[kindBox.currentIndex],
                                              addressField.text, descriptionField.text,
                                              contacts[contactBox.currentIndex])
    }
    remove: function () { return controller.removeLocation(item.id) }

    KanteSectionLabel { text: form.texts.t("location.name") }
    KanteTextField {
        id: nameField
        objectName: "nameField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("location.name")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("locations.kind") }
    KanteComboBox {
        id: kindBox
        objectName: "kindBox"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("locations.kind")
        model: form.kinds.map(k => form.texts.t(k === "" ? "locations.noKind" : "locationKind." + k))
        onModelChanged: form.showChoices()
        onActivated: index => form.chosenKind = form.kinds[index]
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("locations.address") }
    KanteTextArea {
        id: addressField
        objectName: "addressField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("locations.address")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("locations.description") }
    KanteTextArea {
        id: descriptionField
        objectName: "descriptionField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("locations.description")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("locations.contact") }
    KanteComboBox {
        id: contactBox
        objectName: "contactBox"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("locations.contact")
        model: [form.texts.t("locations.noContact")].concat(form.persons.map(p => p.name))
        onModelChanged: form.showChoices()
        onActivated: index => form.chosenContact = form.contacts[index]
    }
}
