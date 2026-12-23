import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// D-22: the sheet of the scene on view. Story day, pre-stop, planned shooting time, continuity and
// the note for the production; the figures (those with a cue are fixed, silent ones and extras
// come and go); the elements per category, only the categories that have some; and what the set
// suggests; figures the action names are suggested below the figures (K-68). A field is taken
// when its editing ends: one undo step per change. A figure's chip shows its look and opens the
// menu of its looks (D-25); costume and make-up also list the elements of the looks worn, without
// a cross: they leave with the look. An element's own chip opens its quantity and note in this
// scene (K-66).
//
//  ┌ 12  INT. SAAL – TAG ────────────────────────┐
//  │ Spieltag [3]  Vorstopp [1:30]  Drehdauer [2:00]│
//  │ FIGUREN   ANNA · Ölzeug, nass  BERT  [Fischer ×3 ×]  [Figur hinzufügen ▾]│
//  │ KOSTÜM    [Ölzeug (nass) · Look Anna]  [ ____ ]│
//  │ REQUISITE [Brief ×] [Kerze ×]  [ ____ ]        │
//  │ [Kategorie hinzufügen ▾]                       │
//  │ VORSCHLÄGE AUS DEM SET  ┆Vase┆ ✓ ×              │
//  └────────────────────────────────────────────────┘
KanteScrollArea {
    id: sheetView

    required property var texts
    required property var controller

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var sheet: project.sheet || null
    readonly property var scene: (project.scenes || []).find(s => s.id === controller.sceneId) || null
    readonly property var categories: project.element_categories || []
    readonly property var elements: project.elements || []
    /// The look "Edit looks …" asks for: its id (empty for none) and its character's.
    signal looksRequested(string look, string character)

    /// Categories opened by "Add category" that have no element yet.
    property var extraCategories: []
    /// The categories a row is shown for, in the catalogue's order.
    readonly property var shownCategories: categories.filter(c => extraCategories.includes(c)
        || (sheet !== null && sheet.categories.some(g => g.category === c)))
    readonly property var otherCategories: categories.filter(c => !shownCategories.includes(c))
    /// Project characters that are neither speaking nor present.
    readonly property var otherFigures: !sheet ? [] : (project.characters || []).filter(c =>
        !sheet.speaking.some(f => f.id === c.id) && !sheet.present.some(f => f.id === c.id))

    onSceneChanged: {
        extraCategories = []
        fill()
    }
    onSheetChanged: fill()

    // The fields show the sheet, except the one being typed in.
    function fill() {
        if (!sheet) {
            return
        }
        const shown = [
            [dayField, sheet.story_day],
            [prestopField, sheet.prestop_text],
            [plannedField, sheet.planned_text],
            [continuityField, sheet.continuity],
            [noteField, sheet.note]
        ]
        for (const [field, text] of shown) {
            if (!field.activeFocus) {
                field.text = text
                field.invalid = false
            }
        }
    }

    // Sends the sheet when a field differs from it; the session reads the times and the field
    // it refuses is marked.
    function commit() {
        if (!sheet || !scene) {
            return
        }
        const same = dayField.text === sheet.story_day && prestopField.text === sheet.prestop_text
            && plannedField.text === sheet.planned_text && continuityField.text === sheet.continuity
            && noteField.text === sheet.note
        if (same) {
            return
        }
        const refused = controller.setSheet(scene.id, dayField.text, prestopField.text, plannedField.text,
                                            continuityField.text, noteField.text)
        prestopField.invalid = refused === "prestop"
        plannedField.invalid = refused === "planned"
    }

    function statusText(status) {
        return texts.t("elementStatus." + status)
    }

    // The names of the category's elements that this scene does not list yet.
    function offered(category) {
        const group = sheet ? sheet.categories.find(g => g.category === category) : null
        const have = group ? group.elements.map(e => e.id) : []
        return elements.filter(e => e.category === category && !have.includes(e.id))
    }

    function add(category, name) {
        if (name.trim() !== "") {
            controller.addElementToScene(scene.id, category, name)
        }
    }

    // The element's chip: its name, and how many the scene needs when that is said.
    function elementText(e) {
        return e.count === null ? e.name : e.name + " × " + e.count
    }

    function elementTip(category, e) {
        const tip = texts.t("sheet.elementTip", {
            category: texts.t("elementCategory." + category), status: statusText(e.status) })
        return [tip, e.note, texts.t("sheet.useEdit")].filter(line => line !== "").join("\n")
    }

    function nameOfFigure(f) {
        return f.group > 0 ? f.name + " ×" + f.group : f.name
    }

    // The figure's chip: its name, and the look it wears in this scene.
    function figureText(f) {
        const look = f.look ? (project.looks || []).find(l => l.id === f.look) : null
        return look ? nameOfFigure(f) + " · " + look.name : nameOfFigure(f)
    }

    ColumnLayout {
        id: column
        x: Kirigami.Units.largeSpacing
        y: Kirigami.Units.largeSpacing
        width: Math.min(parent.width - Kirigami.Units.largeSpacing * 2, Kirigami.Units.gridUnit * 50)
        spacing: Kirigami.Units.largeSpacing

        QQC2.Label {
            objectName: "noScene"
            visible: !sheetView.sheet
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: sheetView.texts.t("sheet.none")
        }

        KanteHeading {
            objectName: "sheetTitle"
            visible: sheetView.sheet !== null && sheetView.scene !== null
            Layout.fillWidth: true
            level: 3
            text: sheetView.scene ? (sheetView.scene.number + "  " + sheetView.scene.heading).trim() : ""
        }

        Flow {
            visible: sheetView.sheet !== null
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            ColumnLayout {
                spacing: 0
                KanteSectionLabel { text: sheetView.texts.t("sheet.storyDay") }
                KanteTextField {
                    id: dayField
                    objectName: "dayField"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 6
                    Accessible.name: sheetView.texts.t("sheet.storyDay")
                    onEditingFinished: sheetView.commit()
                    onTextEdited: daySuggest.dismissed = false
                    onActiveFocusChanged: daySuggest.dismissed = false
                    Keys.onDownPressed: daySuggest.move(1)
                    Keys.onUpPressed: daySuggest.move(-1)
                    Keys.onReturnPressed: event => event.accepted = daySuggest.take()
                    Keys.onEnterPressed: event => event.accepted = daySuggest.take()
                    Keys.onEscapePressed: daySuggest.dismissed = true

                    DaySuggest {
                        id: daySuggest
                        objectName: "daySuggest"
                        field: dayField
                        texts: sheetView.texts
                        days: (sheetView.sheet && sheetView.sheet.story_day_options) || []
                        onPicked: day => {
                            dayField.text = day
                            dismissed = true
                            sheetView.commit()
                        }
                    }
                }
            }
            ColumnLayout {
                spacing: 0
                KanteSectionLabel { text: sheetView.texts.t("sheet.prestop") }
                KanteTextField {
                    id: prestopField
                    objectName: "prestopField"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 7
                    Accessible.name: sheetView.texts.t("sheet.prestop")
                    onTextEdited: invalid = false
                    onEditingFinished: sheetView.commit()
                }
            }
            ColumnLayout {
                spacing: 0
                KanteSectionLabel { text: sheetView.texts.t("sheet.planned") }
                KanteTextField {
                    id: plannedField
                    objectName: "plannedField"
                    Layout.preferredWidth: Kirigami.Units.gridUnit * 10
                    Accessible.name: sheetView.texts.t("sheet.planned")
                    onTextEdited: invalid = false
                    onEditingFinished: sheetView.commit()
                }
            }
        }

        ColumnLayout {
            visible: sheetView.sheet !== null
            Layout.fillWidth: true
            spacing: 0
            KanteSectionLabel { text: sheetView.texts.t("sheet.continuity") }
            KanteTextField {
                id: continuityField
                objectName: "continuityField"
                Layout.fillWidth: true
                Accessible.name: sheetView.texts.t("sheet.continuity")
                onEditingFinished: sheetView.commit()
            }
        }

        ColumnLayout {
            visible: sheetView.sheet !== null
            Layout.fillWidth: true
            spacing: 0
            KanteSectionLabel { text: sheetView.texts.t("sheet.note") }
            KanteTextField {
                id: noteField
                objectName: "noteField"
                Layout.fillWidth: true
                Accessible.name: sheetView.texts.t("sheet.note")
                onEditingFinished: sheetView.commit()
            }
        }

        // The figures: a cue in the book fixes a chip, the others can leave.
        ColumnLayout {
            visible: sheetView.sheet !== null
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: sheetView.texts.t("sheet.characters"); rule: true; Layout.fillWidth: true }
            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: sheetView.sheet ? sheetView.sheet.speaking : []
                    delegate: KanteChip {
                        id: speakingChip
                        required property var modelData
                        objectName: "speaking." + modelData.id
                        text: sheetView.figureText(modelData)
                        chipColor: KanteStyle.labelColor(modelData.color)
                        toolTip: sheetView.texts.t("sheet.speaks") + " · "
                            + sheetView.texts.t("sheet.lookChoose", { name: modelData.name })
                        onClicked: lookMenu.openFor(modelData, speakingChip)
                    }
                }
                Repeater {
                    model: sheetView.sheet ? sheetView.sheet.present : []
                    delegate: KanteChip {
                        id: presentChip
                        required property var modelData
                        objectName: "present." + modelData.id
                        text: sheetView.figureText(modelData)
                        chipColor: KanteStyle.labelColor(modelData.color)
                        removable: true
                        toolTip: sheetView.texts.t("sheet.lookChoose", { name: modelData.name })
                        onClicked: lookMenu.openFor(modelData, presentChip)
                        removeText: sheetView.texts.t("sheet.characterRemove", { name: "%1" })
                        onRemoveRequested: sheetView.controller.removeSceneCharacter(sheetView.scene.id, modelData.id)
                    }
                }
            }
            // Typing narrows the figures the scene lacks; a pick adds one and the field is empty again.
            KanteSearchCombo {
                id: figureBox
                objectName: "figureBox"
                enabled: sheetView.otherFigures.length > 0
                Layout.preferredWidth: Kirigami.Units.gridUnit * 14
                keepText: false
                Accessible.name: sheetView.texts.t("sheet.addCharacter")
                placeholderText: sheetView.texts.t(enabled ? "sheet.addCharacter" : "sheet.noCharacterLeft")
                model: sheetView.otherFigures.map(f => sheetView.nameOfFigure(f))
                onActivated: index => sheetView.controller.addSceneCharacter(sheetView.scene.id, sheetView.otherFigures[index].id)
            }
            // K-68: figures an action line names that could be there without a line.
            Flow {
                visible: silentRows.count > 0
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Repeater {
                    id: silentRows
                    model: sheetView.sheet ? sheetView.sheet.silent_suggestions || [] : []
                    delegate: SuggestionRow {
                        required property var modelData
                        objectName: "silent." + modelData.id
                        text: sheetView.nameOfFigure(modelData)
                        chipColor: KanteStyle.labelColor(modelData.color)
                        removeText: sheetView.texts.t("sheet.exclude", { name: "%1" })
                        takeName: sheetView.texts.t("sheet.take", { name: modelData.name })
                        toolTip: sheetView.texts.t("sheet.suggestionSilent")
                        onExcluded: sheetView.controller.excludeSceneCharacter(sheetView.scene.id, modelData.id)
                        onTaken: sheetView.controller.addSceneCharacter(sheetView.scene.id, modelData.id)
                    }
                }
            }
        }

        // The elements: a row for each category that has some.
        ColumnLayout {
            visible: sheetView.sheet !== null
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: sheetView.texts.t("sheet.elements"); rule: true; Layout.fillWidth: true }
            QQC2.Label {
                objectName: "noElements"
                visible: sheetView.shownCategories.length === 0
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: sheetView.texts.t("sheet.noElements")
            }

            Repeater {
                model: sheetView.shownCategories
                delegate: ColumnLayout {
                    id: categoryRow
                    required property string modelData
                    readonly property var own: sheetView.sheet.categories.find(g => g.category === modelData)
                    objectName: "category." + modelData
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    KanteSectionLabel { text: sheetView.texts.t("elementCategory." + categoryRow.modelData) }
                    Flow {
                        Layout.fillWidth: true
                        visible: categoryRow.own !== undefined
                        spacing: Kirigami.Units.smallSpacing

                        Repeater {
                            model: categoryRow.own ? categoryRow.own.elements : []
                            // D-23: an element whose spots the text no longer has says so beside
                            // its chip; the hint can be dropped, the element stays.
                            delegate: RowLayout {
                                id: elementRow
                                required property var modelData
                                spacing: Kirigami.Units.smallSpacing

                                ElementChip {
                                    objectName: "element." + elementRow.modelData.id
                                    text: sheetView.elementText(elementRow.modelData)
                                    status: elementRow.modelData.status
                                    removable: true
                                    removeText: sheetView.texts.t("sheet.elementRemove", { name: "%1" })
                                    toolTip: sheetView.elementTip(categoryRow.modelData, elementRow.modelData)
                                    onClicked: useForm.show(sheetView.scene.id, elementRow.modelData)
                                    onRemoveRequested: sheetView.controller.removeSceneElement(sheetView.scene.id, elementRow.modelData.id)
                                }
                                QQC2.Label {
                                    objectName: "lost." + elementRow.modelData.id
                                    visible: elementRow.modelData.lost === true
                                    text: sheetView.texts.t("sheet.lost")
                                    color: KanteStyle.warningColor
                                }
                                KanteButton {
                                    objectName: "forget." + elementRow.modelData.id
                                    visible: elementRow.modelData.lost === true
                                    size: KanteButton.Size.Small
                                    text: "×"
                                    Accessible.name: sheetView.texts.t("sheet.forgetLost", { name: elementRow.modelData.name })
                                    onClicked: sheetView.controller.forgetLost(sheetView.scene.id, elementRow.modelData.id)
                                }
                            }
                        }
                        // Worn through a look: no cross, they leave with the look.
                        Repeater {
                            model: categoryRow.own ? categoryRow.own.from_looks : []
                            delegate: ElementChip {
                                required property var modelData
                                objectName: "lookElement." + modelData.id
                                text: sheetView.texts.t("sheet.lookElement", {
                                    name: modelData.name, figure: modelData.figure })
                                status: modelData.status
                                interactive: false
                                toolTip: sheetView.texts.t("sheet.elementTip", {
                                    category: sheetView.texts.t("elementCategory." + categoryRow.modelData),
                                    status: sheetView.statusText(modelData.status) })
                            }
                        }
                    }
                    // Typing narrows the elements of this category the scene lacks; Enter takes the
                    // one under the cursor, or makes the typed one.
                    KanteSearchCombo {
                        objectName: "add." + categoryRow.modelData
                        Layout.preferredWidth: Kirigami.Units.gridUnit * 18
                        keepText: false
                        allowNew: true
                        model: sheetView.offered(categoryRow.modelData).map(e => e.name)
                        placeholderText: sheetView.texts.t("sheet.elementAdd", {
                            category: sheetView.texts.t("elementCategory." + categoryRow.modelData) })
                        newText: sheetView.texts.t("form.add") + " “%1”"
                        onActivated: index => sheetView.add(categoryRow.modelData, model[index])
                        onNewEntered: text => sheetView.add(categoryRow.modelData, text)
                    }
                }
            }

            KanteComboBox {
                objectName: "categoryBox"
                visible: sheetView.otherCategories.length > 0
                Layout.preferredWidth: Kirigami.Units.gridUnit * 14
                Accessible.name: sheetView.texts.t("sheet.addCategory")
                displayText: sheetView.texts.t("sheet.addCategory")
                model: sheetView.otherCategories.map(c => sheetView.texts.t("elementCategory." + c))
                currentIndex: -1
                onActivated: index => {
                    sheetView.extraCategories = sheetView.extraCategories.concat([sheetView.otherCategories[index]])
                    currentIndex = -1
                }
            }
        }

        // Elements this sheet does not list that the set offers or whose name is in the scene's
        // text (D-23).
        ColumnLayout {
            visible: sheetView.sheet !== null && sheetView.sheet.suggestions.length > 0
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: sheetView.texts.t("sheet.suggestions"); rule: true; Layout.fillWidth: true }
            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.largeSpacing

                Repeater {
                    model: sheetView.sheet ? sheetView.sheet.suggestions : []
                    delegate: SuggestionRow {
                        id: suggestion
                        required property var modelData
                        objectName: "suggestion." + modelData.element
                        text: modelData.name
                        chipColor: KanteStyle.mutedTextColor
                        removeText: sheetView.texts.t("sheet.exclude", { name: "%1" })
                        takeName: sheetView.texts.t("sheet.take", { name: modelData.name })
                        toolTip: sheetView.texts.t("elementCategory." + modelData.category)
                            + " · " + (modelData.object === null ? sheetView.texts.t("sheet.suggestionText")
                                : sheetView.texts.t("sheet.suggestionFrom", { object: modelData.object }))
                        onExcluded: sheetView.controller.excludeSuggestion(sheetView.scene.id, modelData.element)
                        onTaken: sheetView.controller.takeSuggestion(sheetView.scene.id, modelData.element)
                    }
                }
            }
        }
    }

    // The margin below the column: the scroll area is as high as its children.
    Item {
        y: column.y + column.height
        width: 1
        height: Kirigami.Units.largeSpacing
    }

    LookMenu {
        id: lookMenu
        objectName: "lookMenu"
        texts: sheetView.texts
        controller: sheetView.controller
        scene: sheetView.scene ? sheetView.scene.id : ""
        looks: sheetView.project.looks || []
        onNewRequested: figure => lookForm.show(lookMenu.scene, figure.id)
        onEditRequested: figure => sheetView.looksRequested(figure.look || "", figure.id)
    }

    ElementUseForm {
        id: useForm
        objectName: "useForm"
        texts: sheetView.texts
        controller: sheetView.controller
    }

    LookForm {
        id: lookForm
        objectName: "sheetLookForm"
        texts: sheetView.texts
        controller: sheetView.controller
        characters: sheetView.project.characters || []
    }
}
