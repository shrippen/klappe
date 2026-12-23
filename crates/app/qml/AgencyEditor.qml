import QtQuick
import QtQuick.Layouts
import Kante

// N-54: one agency: name, contact person, phone and mail. Without an `item` the form makes a new
// one from the name; the rest is changed afterwards.
EditorPane {
    id: form

    title: texts.t(item ? "team.editAgency" : "team.newAgencyTitle")
    applyText: texts.t(item ? "form.apply" : "form.add")
    canApply: agencyNameField.text.trim() !== ""
    removeQuestion: item ? texts.t("remove.agency", { name: item.name }) : ""

    values: function () { return [item.name, item.contact_person, item.phone, item.mail] }

    load: function () {
        agencyNameField.text = item ? item.name : ""
        contactPersonField.text = item && item.contact_person ? item.contact_person : ""
        agencyPhoneField.text = item && item.phone ? item.phone : ""
        agencyMailField.text = item && item.mail ? item.mail : ""
    }

    submit: function () {
        if (!item) {
            return controller.addAgency(agencyNameField.text)
        }
        return controller.editAgency(item.id, agencyNameField.text, contactPersonField.text,
                                     agencyPhoneField.text, agencyMailField.text)
    }
    remove: function () { return controller.removeAgency(item.id) }

    KanteSectionLabel { text: form.texts.t("field.name") }
    KanteTextField {
        id: agencyNameField
        objectName: "agencyNameField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("field.name")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.contactPerson") }
    KanteTextField {
        id: contactPersonField
        objectName: "contactPersonField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.contactPerson")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.phone") }
    KanteTextField {
        id: agencyPhoneField
        objectName: "agencyPhoneField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.phone")
    }

    KanteSectionLabel { visible: form.item !== null; text: form.texts.t("team.mail") }
    KanteTextField {
        id: agencyMailField
        objectName: "agencyMailField"
        visible: form.item !== null
        Layout.fillWidth: true
        Accessible.name: form.texts.t("team.mail")
    }
}
