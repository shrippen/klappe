import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData

// Besetzung, tab "Profil" (K-60, D-80): what a casting reads about one role. Every field may stay
// empty. A choice goes in at once, a typed field when it is left; one undo step each. The ages go
// in on their own, so a refused age holds nothing else back. Choosing another role sends what was
// typed to the role it was typed for.
//
//  ┌ Anna ───────────────────────────────────┐
//  │ ROLLENGRÖSSE [Hauptdarsteller ▾] [Foto] │
//  │ SPIELALTER   [von] [bis]         [    ] │
//  │ GESCHLECHT   [keine Angabe ▾]           │
//  │ IN EINEM SATZ [                       ] │
//  │ BESCHREIBUNG  [                       ] │
//  └─────────────────────────────────────────┘
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// The role, `{ id, name, group, profile }`.
    property var role: null
    /// The project folder as a `file://` URL.
    property string folderUrl: ""

    // The names the project file uses; "" is not stated.
    readonly property var sizes: [""].concat(ChoiceData.of(controller.choicesJson).roleSize)
    readonly property var genders: [""].concat(ChoiceData.of(controller.choicesJson).gender)
    readonly property var ageKeys: ["ageFrom", "ageTo"]
    readonly property var textKeys: ["size", "gender", "summary", "description"]

    /// The role the fields belong to, and what they showed when last filled.
    property string shownId: ""
    property var shown: ({ size: "", gender: "", ageFrom: "", ageTo: "", summary: "", description: "" })

    spacing: Kirigami.Units.smallSpacing

    onRoleChanged: fill()
    Component.onCompleted: fill()

    function stored() {
        const profile = role && role.profile ? role.profile : {}
        const age = value => value === undefined || value === null ? "" : String(value)
        return {
            size: profile.role_size || "",
            gender: profile.gender || "",
            ageFrom: age(profile.age_from),
            ageTo: age(profile.age_to),
            summary: profile.summary || "",
            description: profile.description || ""
        }
    }

    function flag(key) {
        return role !== null && role.profile !== undefined && role.profile[key] === true
    }

    // The boxes go back to what is stored, also when the change was refused.
    function commitFlags() {
        controller.setRoleFlags(shownId, offBox.checked, minorBox.checked)
        offBox.checked = Qt.binding(() => form.flag("off_only"))
        minorBox.checked = Qt.binding(() => form.flag("minor"))
    }

    function typed() {
        return {
            size: sizes[Math.max(0, sizeBox.currentIndex)],
            gender: genders[Math.max(0, genderBox.currentIndex)],
            ageFrom: fromField.text.trim(),
            ageTo: toField.text.trim(),
            // One line, as the project keeps it: a paste may bring line breaks.
            summary: summaryField.text.trim().replace(/\s+/g, " "),
            description: descriptionField.text
        }
    }

    // The project keeps texts without the blanks at their ends, so those are no change.
    function same(a, b) {
        return a.trim() === b.trim()
    }

    function differs(values, keys) {
        return keys.some(key => !same(values[key], shown[key]))
    }

    function show(values) {
        sizeBox.currentIndex = sizes.indexOf(values.size)
        genderBox.currentIndex = genders.indexOf(values.gender)
        fromField.text = values.ageFrom
        toField.text = values.ageTo
        summaryField.text = values.summary
        descriptionField.text = values.description
    }

    // Another role: its fields, then what was typed goes to the role before. The same role
    // changed (undo, the other tab): every field follows except those typed in and not sent.
    function fill() {
        const id = role ? role.id : ""
        const before = shownId
        const values = typed()
        const next = stored()

        if (id === before) {
            const kept = {}
            for (const key in next) {
                const sent = same(values[key], shown[key]) || same(values[key], next[key])
                kept[key] = sent ? next[key] : values[key]
            }
            shown = next
            show(kept)
            return
        }

        const sendAges = before !== "" && differs(values, ageKeys)
        const sendTexts = before !== "" && differs(values, textKeys)
        shownId = id
        shown = next
        show(next)
        fromField.invalid = false
        toField.invalid = false

        if (sendAges) {
            controller.setRoleAges(before, values.ageFrom, values.ageTo)
        }
        if (sendTexts) {
            controller.setRoleProfile(before, values.size, values.gender, values.summary, values.description)
        }
    }

    function commitTexts() {
        const values = typed()
        if (shownId !== "" && differs(values, textKeys)) {
            controller.setRoleProfile(shownId, values.size, values.gender, values.summary, values.description)
        }
    }

    // A refused age stays in its field, marked.
    function commitAges() {
        const values = typed()
        if (shownId === "" || !differs(values, ageKeys)) {
            return
        }
        const refused = !controller.setRoleAges(shownId, values.ageFrom, values.ageTo)
        fromField.invalid = refused
        toField.invalid = refused
    }

    KanteHeading {
        Layout.fillWidth: true
        level: 4
        text: form.role ? (form.role.group > 0 ? form.role.name + " ×" + form.role.group : form.role.name) : ""
    }

    // The choices and the photo beside each other, so the photo takes no height of its own.
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            spacing: form.spacing

            KanteSectionLabel { text: form.texts.t("role.size") }
            KanteComboBox {
                id: sizeBox
                objectName: "sizeBox"
                Layout.fillWidth: true
                Accessible.name: form.texts.t("role.size")
                model: form.sizes.map(s => form.texts.t(s === "" ? "role.unstated" : "role.size." + s))
                onModelChanged: currentIndex = form.sizes.indexOf(form.shown.size)
                onActivated: form.commitTexts()
            }

            KanteSectionLabel { text: form.texts.t("role.age") }
            RowLayout {
                spacing: Kirigami.Units.smallSpacing

                KanteTextField {
                    id: fromField
                    objectName: "ageFromField"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                    placeholderText: form.texts.t("role.ageFrom")
                    Accessible.name: form.texts.t("role.age") + " " + form.texts.t("role.ageFrom")
                    inputMethodHints: Qt.ImhDigitsOnly
                    onTextEdited: invalid = false
                    onEditingFinished: form.commitAges()
                }
                KanteTextField {
                    id: toField
                    objectName: "ageToField"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                    placeholderText: form.texts.t("role.ageTo")
                    Accessible.name: form.texts.t("role.age") + " " + form.texts.t("role.ageTo")
                    inputMethodHints: Qt.ImhDigitsOnly
                    onTextEdited: invalid = false
                    onEditingFinished: form.commitAges()
                }
            }

            KanteSectionLabel { text: form.texts.t("role.gender") }
            KanteComboBox {
                id: genderBox
                objectName: "genderBox"
                Layout.fillWidth: true
                Accessible.name: form.texts.t("role.gender")
                model: form.genders.map(g => form.texts.t(g === "" ? "role.unstated" : "role.gender." + g))
                onModelChanged: currentIndex = form.genders.indexOf(form.shown.gender)
                onActivated: form.commitTexts()
            }
        }
        RolePhoto {
            objectName: "rolePhoto"
            Layout.alignment: Qt.AlignTop
            texts: form.texts
            controller: form.controller
            role: form.role
            folderUrl: form.folderUrl
        }
    }

    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        QQC2.CheckBox {
            id: offBox
            objectName: "offOnlyBox"
            text: form.texts.t("role.offOnly")
            Accessible.name: text
            checked: form.flag("off_only")
            onClicked: form.commitFlags()

            KanteCheckSkin {
                control: offBox
                shape: KanteCheckSkin.Shape.Box
            }
        }
        QQC2.CheckBox {
            id: minorBox
            objectName: "minorBox"
            text: form.texts.t("role.minor")
            Accessible.name: text
            checked: form.flag("minor")
            onClicked: form.commitFlags()

            KanteCheckSkin {
                control: minorBox
                shape: KanteCheckSkin.Shape.Box
            }
        }
    }

    KanteSectionLabel { text: form.texts.t("role.summary") }
    KanteTextField {
        id: summaryField
        objectName: "summaryField"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("role.summary")
        onEditingFinished: form.commitTexts()
    }

    KanteSectionLabel { text: form.texts.t("role.description") }
    KanteTextArea {
        id: descriptionField
        objectName: "descriptionField"
        Layout.fillWidth: true
        maxLines: 10
        Accessible.name: form.texts.t("role.description")

        // A text area has no "editing finished": it is left when it loses the focus.
        Connections {
            target: descriptionField.area
            function onActiveFocusChanged() {
                if (!descriptionField.area.activeFocus) {
                    form.commitTexts()
                }
            }
        }
    }
}
