import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// N-52: what costume and catering ask about a person, folded away until asked for. Confidential:
// diet and allergies are health data.
ColumnLayout {
    id: more

    required property var texts
    property bool expanded: false
    /// Whose fields are shown; "" for none.
    property string shownId: ""

    /// The keys of the fields, as `PersonDetails` names them.
    readonly property var keys: ["clothing_size", "height", "shoe_size", "diet", "allergies", "emergency_name", "emergency_phone"]
    readonly property var fields: [clothingSizeField, heightField, shoeSizeField, dietField, allergiesField, emergencyNameField, emergencyPhoneField]

    /// The stored values of `person`, in the order of `keys`; "" for none.
    function stored(person) {
        return keys.map(key => person && person[key] ? person[key] : "")
    }

    function show(person) {
        const id = person ? person.id : ""
        // Folded again for another person: the details are confidential.
        if (id !== shownId) {
            expanded = false
            shownId = id
        }
        stored(person).forEach((value, i) => fields[i].text = value)
    }

    function typed() {
        const found = {}
        keys.forEach((key, i) => found[key] = fields[i].text)
        return found
    }

    function differs(person) {
        return stored(person).some((value, i) => value !== fields[i].text)
    }

    spacing: Kirigami.Units.smallSpacing

    KanteButton {
        objectName: "moreButton"
        // A mark in the text: not every system has an icon theme.
        text: (more.expanded ? "▾ " : "▸ ") + more.texts.t("team.more")
        Accessible.name: more.texts.t("team.more")
        Accessible.checkable: true
        Accessible.checked: more.expanded
        onClicked: more.expanded = !more.expanded
    }

    ColumnLayout {
        objectName: "moreFields"
        visible: more.expanded
        Layout.fillWidth: true
        spacing: more.spacing

        QQC2.Label {
            objectName: "confidentialHint"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: more.texts.t("team.confidential")
        }

        KanteSectionLabel { text: more.texts.t("team.clothingSize") }
        KanteTextField {
            id: clothingSizeField
            objectName: "clothingSizeField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.clothingSize")
        }

        KanteSectionLabel { text: more.texts.t("team.height") }
        KanteTextField {
            id: heightField
            objectName: "heightField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.height")
        }

        KanteSectionLabel { text: more.texts.t("team.shoeSize") }
        KanteTextField {
            id: shoeSizeField
            objectName: "shoeSizeField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.shoeSize")
        }

        KanteSectionLabel { text: more.texts.t("team.diet") }
        KanteTextField {
            id: dietField
            objectName: "dietField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.diet")
        }
        Flow {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: ["team.vegetarian", "team.vegan"]
                delegate: KanteButton {
                    required property string modelData
                    objectName: modelData
                    size: KanteButton.Size.Small
                    text: more.texts.t(modelData)
                    onClicked: dietField.text = more.texts.t(modelData)
                }
            }
        }

        KanteSectionLabel { text: more.texts.t("team.allergies") }
        KanteTextField {
            id: allergiesField
            objectName: "allergiesField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.allergies")
        }

        KanteSectionLabel { text: more.texts.t("team.emergencyName") }
        KanteTextField {
            id: emergencyNameField
            objectName: "emergencyNameField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.emergencyName")
        }

        KanteSectionLabel { text: more.texts.t("team.emergencyPhone") }
        KanteTextField {
            id: emergencyPhoneField
            objectName: "emergencyPhoneField"
            Layout.fillWidth: true
            Accessible.name: more.texts.t("team.emergencyPhone")
        }
    }
}
