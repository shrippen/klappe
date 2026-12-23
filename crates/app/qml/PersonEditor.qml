import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-26, N-52, N-54: one person of the team. Name, department, function and agency, the contact:
// phone, mail and address (one line each), and the folded details. Without an `item` the form makes a new person: name and
// department only, the rest is changed afterwards. Deleting asks first and says that the castings
// and responsibilities of the person go too.
EditorPane {
    id: form

    /// The department names in the catalogue's order.
    property var departments: []
    /// The agencies, `{ id, name }` each.
    property var agencies: []
    /// The agency the box stands for, "" for none; a new name makes one on apply.
    property string agencyName: ""
    /// What is typed into the agency box and not yet taken; "" for nothing.
    property string typedAgency: ""
    /// The row marked in the open list of the box, -1 while it is closed. Kept here: at Tab the
    /// box closes its list and drops its filter before the focus loss is heard of.
    property int markedRow: -1
    readonly property var agencyNames: {
        const names = agencies.map(a => a.name)
        return agencyName === "" || names.indexOf(agencyName) >= 0 ? names : names.concat([agencyName])
    }
    /// What the department box stands for: it falls back to its first entry when its model
    /// changes, so the choice is kept here.
    property string chosen: ""

    title: texts.t(item ? "team.edit" : "team.new")
    applyText: texts.t(item ? "form.apply" : "form.add")
    canApply: nameField.text.trim() !== ""
    removeQuestion: item ? texts.t("remove.person", { name: item.name }) : ""

    // The department the box shows; "" for none (the first entry).
    function chosenDepartment() {
        return departmentBox.currentIndex <= 0 ? "" : departments[departmentBox.currentIndex - 1]
    }

    values: function () {
        return [item.name, item.department, item.function, item.agency, item.phone, item.mail, item.address]
            .concat(more.stored(item))
    }

    load: function () {
        nameField.text = item ? item.name : ""
        chosen = item && item.department ? item.department : ""
        functionField.text = item ? item.function : ""
        agencyName = item ? item.agency : ""
        typedAgency = ""
        phoneField.text = item ? item.phone : ""
        mailField.text = item ? item.mail : ""
        addressField.text = item ? item.address : ""
        more.show(item)
        showDepartment()
        showAgency()
    }

    function showAgency() {
        agencyBox.currentIndex = agencyName === "" ? 0 : agencyNames.indexOf(agencyName) + 1
    }

    // Only what happens with the focus in the box counts, not its closing when the focus leaves.
    function noteMark() {
        if (agencyBox.activeFocus) {
            markedRow = agencyBox.popupOpen ? agencyBox.highlighted : -1
        }
    }

    // Takes what is typed: the marked row of the list, as Enter does; without one the agency
    // of exactly that name, else the text as a new one. Never a partial match by itself.
    function takeAgency() {
        const text = typedAgency
        if (text === "") {
            return
        }
        typedAgency = ""
        const folded = text.toLowerCase()
        const names = agencyBox.model.map(name => name.toLowerCase())
        let at = names.indexOf(folded)
        if (markedRow >= 0) {
            // The rows as the box filters them; the one after the matches is "new".
            const rows = names.map((name, i) => i).filter(i => names[i].indexOf(folded) >= 0)
            at = markedRow < rows.length ? rows[markedRow] : -1
        }
        agencyName = at < 0 ? text : at === 0 ? "" : agencyNames[at - 1]
        agencyBox.close()
        showAgency()
    }

    function showDepartment() {
        departmentBox.currentIndex = departments.indexOf(chosen) + 1
    }

    onDepartmentsChanged: showDepartment()
    onAgenciesChanged: showAgency()

    // One edit for the whole form, only when something changed: one undo step.
    submit: function () {
        takeAgency()
        if (!item) {
            return controller.addPerson(nameField.text, chosenDepartment())
        }
        const changed = nameField.text !== item.name || chosenDepartment() !== (item.department || "")
            || functionField.text !== item.function || agencyName !== item.agency
            || phoneField.text !== item.phone || mailField.text !== item.mail
            || addressField.text !== item.address || more.differs(item)
        return !changed || controller.editPerson(item.id, nameField.text, chosenDepartment(),
                                                 functionField.text, agencyName,
                                                 phoneField.text, mailField.text, addressField.text,
                                                 more.differs(item) ? JSON.stringify(more.typed()) : "")
    }
    remove: function () { return controller.removePerson(item.id) }

    KanteSectionLabel { text: form.texts.t("field.name") }
    KanteTextField {
        id: nameField
        objectName: "nameField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("field.name")
    }

    KanteSectionLabel { text: form.texts.t("team.department") }
    KanteComboBox {
        id: departmentBox
        objectName: "departmentBox"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.department")
        model: [form.texts.t("team.noDepartment")].concat(form.departments.map(d => form.texts.t("department." + d)))
        onModelChanged: form.showDepartment()
        onActivated: index => form.chosen = index <= 0 ? "" : form.departments[index - 1]
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.function") }
    KanteTextField {
        id: functionField
        objectName: "functionField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.function")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.agency") }
    KanteSearchCombo {
        id: agencyBox
        objectName: "agencyBox"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.agency")
        allowNew: true
        newText: form.texts.t("team.newAgency")
        model: [form.texts.t("team.noAgency")].concat(form.agencyNames)
        // The agencies may have moved in the list.
        onModelChanged: form.showAgency()
        onActivated: index => {
            form.typedAgency = ""
            form.agencyName = index > 0 ? form.agencyNames[index - 1] : ""
        }
        onNewEntered: text => {
            form.typedAgency = ""
            form.agencyName = text.trim()
            form.showAgency()
        }
        // The box forgets the text when the focus leaves it (Tab), so it is kept here; Escape
        // empties it with the focus still there.
        onQueryChanged: {
            if (query !== "" || activeFocus) {
                form.typedAgency = query
            }
        }
        onPopupOpenChanged: form.noteMark()
        onHighlightedChanged: form.noteMark()
        onActiveFocusChanged: {
            if (!activeFocus) {
                form.takeAgency()
            }
        }
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.phone") }
    KanteTextField {
        id: phoneField
        objectName: "phoneField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.phone")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.mail") }
    KanteTextField {
        id: mailField
        objectName: "mailField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.mail")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.address") }
    KanteTextField {
        id: addressField
        objectName: "addressField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.address")
    }

    PersonMore {
        id: more
        objectName: "personMore"
        visible: form.item !== null
        Layout.fillWidth: true
        texts: form.texts
    }
}
