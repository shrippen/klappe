import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// The card of the selected shot in the shot panel (D-05): its fields, the 180° axis, the effect,
// the camera view, the storyboard picture and the notes, edited in place (LH-71). A field left
// unchanged edits nothing; a change leaves as `sent`, a refusal as `turnedDown`, which the panel
// counts in `refused` and the fields' text bindings read, so they snap back to the model.
QQC2.ScrollView {
    id: card

    required property var texts
    required property var controller
    property var shot: null
    /// The panel's count of refused values; the text bindings read it.
    property int refused: 0
    /// Cameras (`{ id, name }`) and figures of the plan, the pair of the 180° axis (`{ a, b, own }`
    /// or null) and the lists the boxes offer.
    property var cameras: []
    property var figures: []
    property var axis: null
    property var sizes: []
    property var angles: []
    property var movements: []
    /// The shot's own lens as text, and what the camera's marks state of it (LH-33).
    property string ownLens: ""
    property bool lensMarked: false
    property string markedLens: ""

    /// One field of shot `id` is to be changed.
    signal sent(string id, string field, var value)
    /// A value was refused.
    signal turnedDown()
    /// The storyboard picture is to be picked: ShotFields owns the file dialog.
    signal imageRequested()

    contentWidth: availableWidth

    // The setups the shot can join (LH-77), counted without the shot itself.
    readonly property var setupChoices: shot ? JSON.parse(controller.setupChoices(shot.id)) : []
    readonly property string ownSetup: shot && shot.setup_of ? shot.setup_of : ""

    function setupLabel(c) {
        return texts.t("shot.setupChoice", { setup: c.setup, camera: c.camera_label, lens: texts.num(c.lens_mm, 1), first: c.first_number })
    }

    // The entry of the box: 0 is "automatisch", else the setup the shot follows; none when its
    // target is gone.
    function setupIndex() {
        if (ownSetup === "") {
            return 0
        }
        if (shot.setup_lost) {
            return -1
        }
        return setupChoices.findIndex(c => c.setup === shot.setup) + 1 || -1
    }

    // Sends `value` of the selected shot unless it is what the field showed.
    function commit(field, value, shown) {
        if (value === shown) {
            return
        }
        sent(shot.id, field, value)
    }

    // Sets one end of the axis to the figure `id`; the other end stays.
    function setAxisEnd(end, id) {
        const pair = axis ? { a: axis.a, b: axis.b } : { a: "", b: "" }
        pair[end] = id
        if (!controller.setAxis(pair.a, pair.b)) {
            turnedDown()
        }
    }

    // Couples the shot's camera to the figure `id`, or lets it go with an empty id.
    function follow(id) {
        if (id === shot.follows) {
            return
        }
        if (!controller.setFollow(shot.camera, id)) {
            turnedDown()
        }
    }

    // Q3-02: a form taller than the card shows its scroll bar (a mouse without a wheel
    // drags it) and scrolls by key where the focused field leaves the key alone.
    QQC2.ScrollBar.vertical.policy: contentHeight > availableHeight ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AlwaysOff
    Keys.onPressed: event => {
        const flick = card.contentItem
        const last = Math.max(0, flick.contentHeight - flick.height)
        const target = {
            [Qt.Key_PageDown]: flick.contentY + flick.height,
            [Qt.Key_PageUp]: flick.contentY - flick.height,
            [Qt.Key_End]: last,
            [Qt.Key_Home]: 0
        }[event.key]
        if (target === undefined) {
            return
        }
        flick.contentY = Math.max(0, Math.min(last, target))
        event.accepted = true
    }

    // D-05: the details of the selected shot on a card.
    background: KanteCard {
        objectName: "shotDetailsCard"
        color: KanteStyle.cardColor
        chamfer: KanteStyle.chamferSmall
    }

    ColumnLayout {
        width: parent.width
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            KanteHeading {
                Layout.fillWidth: true
                level: 4
                text: card.shot ? card.texts.t("shot.title", { number: card.shot.number }) : ""
            }
            KanteChip {
                objectName: "cameraChip"
                visible: card.shot !== null && !!card.shot.camera_color
                interactive: false
                chipColor: card.shot && card.shot.camera_color ? KanteStyle.labelColor(card.shot.camera_color) : KanteStyle.textColor
                text: card.shot ? card.shot.camera_label : ""
            }
            KanteChip {
                objectName: "axisChip"
                visible: card.shot !== null && card.shot.axis_jump
                interactive: false
                chipColor: KanteStyle.warningColor
                iconName: "dialog-warning"
                text: card.texts.t("shot.axisJump")
                // Names the shots on the other side of the axis (LH-41).
                toolTip: card.shot ? card.texts.t("shot.axisAgainst", { shots: card.shot.axis_against }) : ""
            }
        }

        GridLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: card.texts.t("field.number") }
            KanteSectionLabel { text: card.texts.t("field.camera") }
            KanteTextField {
                objectName: "numberField"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                text: { card.refused; return card.shot ? card.shot.number : "" }
                onEditingFinished: card.commit("number", text, card.shot.number)
            }
            KanteSearchCombo {
                id: cameraBox
                objectName: "cameraBox"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                // A version has the camera of its base (LH-76).
                enabled: !!card.shot && !card.shot.is_version
                model: card.cameras.map(c => c.name)
                onActivated: index => card.commit("camera", card.cameras[index].id, card.shot.camera)
            }
            // A pick sets the index itself, which ends the binding; Binding keeps it.
            Binding {
                target: cameraBox
                property: "currentIndex"
                value: card.shot ? card.cameras.findIndex(c => c.id === card.shot.camera) : -1
            }
        }

        // Q3-02: the description stands right under number and camera, in view without scrolling.
        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing
            KanteSectionLabel { text: card.texts.t("field.description") }
            KanteTextField {
                objectName: "descriptionField"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                text: { card.refused; return card.shot ? card.shot.description : "" }
                onEditingFinished: card.commit("description", text, card.shot.description)
            }
        }

        GridLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            columns: 2
            columnSpacing: Kirigami.Units.largeSpacing
            rowSpacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: card.texts.t("field.size") }
            KanteSectionLabel { text: card.texts.t("field.movement") }
            KanteComboBox {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                model: card.sizes.map(s => card.texts.t("size." + s))
                currentIndex: card.shot ? card.sizes.indexOf(card.shot.size) : -1
                onActivated: index => card.commit("size", card.sizes[index], card.shot.size)
            }
            KanteComboBox {
                objectName: "movementBox"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                model: card.movements.map(m => card.texts.t("movement." + m))
                currentIndex: card.shot ? card.movements.indexOf(card.shot.movement) : -1
                onActivated: index => card.commit("movement", card.movements[index], card.shot.movement)
            }

            KanteSectionLabel { text: card.texts.t("field.perspective") }
            KanteSectionLabel { text: card.texts.t("field.lens") }
            KanteComboBox {
                objectName: "angleBox"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                model: card.angles.map(a => card.texts.t("angle." + a))
                currentIndex: card.shot ? card.angles.indexOf(card.shot.angle) : -1
                onActivated: index => card.commit("angle", card.angles[index], card.shot.angle)
            }
            // Empty: the shot follows its camera, whose lens is the hint. With lens marks the
            // field only shows theirs.
            KanteTextField {
                objectName: "lensField"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                readOnly: card.lensMarked
                text: { card.refused; return card.lensMarked ? card.markedLens : card.ownLens }
                placeholderText: card.shot ? card.texts.num(card.shot.lens_mm, 1) : ""
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                onEditingFinished: {
                    if (!readOnly) {
                        card.commit("lens", text, card.ownLens)
                    }
                }
            }

            KanteSectionLabel { text: card.texts.t("field.setup") }
            KanteSectionLabel { text: card.texts.t("field.follows") }
            // "automatisch" computes the setup from camera, place and lens; a setup puts the
            // shot with the first shot of that setup by hand (LH-77).
            KanteComboBox {
                objectName: "setupBox"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                model: [card.texts.t("setup.auto")].concat(card.setupChoices.map(c => card.setupLabel(c)))
                currentIndex: card.shot ? card.setupIndex() : -1
                onActivated: index => card.commit("setup", index === 0 ? "" : card.setupChoices[index - 1].first_id, card.ownSetup)
            }
            // The shot's camera follows a figure, keeping distance and angle (LH-37).
            // Index 0 is "none"; the figures come after it.
            KanteSearchCombo {
                id: followBox
                objectName: "followBox"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                model: [card.texts.t("follows.none")].concat(card.figures.map(f => f.name))
                onActivated: index => card.follow(index === 0 ? "" : card.figures[index - 1].id)
            }
            Binding {
                target: followBox
                property: "currentIndex"
                value: { card.refused; return card.shot ? 1 + card.figures.findIndex(f => f.id === card.shot.follows) : -1 }
            }
        }

        QQC2.Label {
            objectName: "setupHint"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            visible: !!card.shot && !!card.shot.setup_lost
            wrapMode: Text.WordWrap
            color: KanteStyle.mutedTextColor
            text: card.shot ? card.texts.t("shot.setupGone", { setup: card.shot.setup }) : ""
        }

        QQC2.Label {
            objectName: "lensHint"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            visible: card.lensMarked
            wrapMode: Text.WordWrap
            color: KanteStyle.mutedTextColor
            text: card.texts.t("shot.lensFromMarks")
        }

        // What the camera's marks do during a shot without a movement of its own (LH-33);
        // the button takes it over.
        RowLayout {
            objectName: "movementHintRow"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            visible: card.shot !== null && !!card.shot.movement_hint
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "movementHint"
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                color: KanteStyle.mutedTextColor
                text: card.shot && card.shot.movement_hint
                      ? card.texts.t("shot.movementHint", { movement: card.texts.t("movement." + card.shot.movement_hint) })
                      : ""
            }
            KanteButton {
                objectName: "movementTake"
                text: card.texts.t("form.apply")
                onClicked: card.commit("movement", card.shot.movement_hint, card.shot.movement)
            }
        }

        // The 180° axis between two figures; the warning above refers to it (LH-40).
        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing
            KanteSectionLabel { text: card.texts.t("field.axis") }
            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
                Repeater {
                    model: ["a", "b"]
                    delegate: KanteSearchCombo {
                        id: axisBox
                        required property string modelData
                        objectName: "axisBox_" + modelData
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: card.figures.map(f => f.name)
                        onActivated: index => card.setAxisEnd(modelData, card.figures[index].id)
                        Binding {
                            target: axisBox
                            property: "currentIndex"
                            value: { card.refused; return card.axis ? card.figures.findIndex(f => f.id === card.axis[axisBox.modelData]) : -1 }
                        }
                    }
                }
            }
            KanteButton {
                objectName: "axisAuto"
                enabled: !!card.axis && card.axis.own
                text: card.texts.t("axis.auto")
                onClicked: card.controller.setAxis("", "")
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing
            KanteSectionLabel { text: card.texts.t("field.shortName") }
            KanteTextField {
                objectName: "shortNameField"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                text: { card.refused; return card.shot && card.shot.short_name ? card.shot.short_name : "" }
                onEditingFinished: card.commit("short_name", text, card.shot.short_name)
            }
        }

        // The effect and the project's checklist of what the shot needs (LH-124, D-55).
        ShotVfx {
            objectName: "shotVfx"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            texts: card.texts
            controller: card.controller
            shot: card.shot
            points: ProjectData.of(card.controller.projectJson).vfx
            refused: card.refused
            onEffectEdited: text => card.sent(card.shot.id, "vfx_effect", text)
            onTurnedDown: card.turnedDown()
        }

        // What the set recorded for the shot, and the checklist points it says are done (E-20).
        ShotFromSet {
            objectName: "shotFromSet"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            texts: card.texts
            controller: card.controller
            shot: card.shot
        }

        // Of the selected shot's camera, under the fields and smaller (D-49).
        CameraView {
            objectName: "cameraView"
            Layout.fillWidth: true
            Layout.maximumHeight: Kirigami.Units.gridUnit * 9
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            texts: card.texts
            controller: card.controller
        }

        // The storyboard picture (LH-74): a file of the project, shown here, in the tile
        // and in the table.
        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.largeSpacing
            Layout.rightMargin: Kirigami.Units.largeSpacing
            spacing: Kirigami.Units.smallSpacing
            KanteSectionLabel { text: card.texts.t("field.image") }
            Image {
                objectName: "shotImage"
                Layout.fillWidth: true
                Layout.preferredHeight: visible ? Kirigami.Units.gridUnit * 5 : 0
                visible: !!card.shot && !!card.shot.image_url
                source: card.shot && card.shot.image_url ? card.shot.image_url : ""
                fillMode: Image.PreserveAspectFit
                sourceSize.width: Kirigami.Units.gridUnit * 24
            }
            // Wraps: three buttons side by side are wider than a narrow column.
            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
                KanteButton {
                    objectName: "shotImagePick"
                    text: card.texts.t("shot.imagePick")
                    onClicked: card.imageRequested()
                }
                KanteButton {
                    objectName: "shotStill"
                    enabled: !!card.shot
                    text: card.texts.t("shot.still")
                    onClicked: {
                        if (!card.controller.shotStill(card.shot.id)) {
                            card.turnedDown()
                        }
                    }
                }
                KanteButton {
                    objectName: "shotImageRemove"
                    enabled: !!card.shot && !!card.shot.image
                    text: card.texts.t("shot.imageRemove")
                    onClicked: {
                        if (!card.controller.setShotImage(card.shot.id, "")) {
                            card.turnedDown()
                        }
                    }
                }
            }
        }

        Repeater {
            model: ["props", "gear", "crew", "note"]
            delegate: ColumnLayout {
                required property string modelData
                Layout.fillWidth: true
                Layout.leftMargin: Kirigami.Units.largeSpacing
                Layout.rightMargin: Kirigami.Units.largeSpacing
                spacing: Kirigami.Units.smallSpacing
                KanteSectionLabel { text: card.texts.t("field." + parent.modelData) }
                KanteTextField {
                    Layout.fillWidth: true
                    Layout.minimumWidth: 0
                    text: { card.refused; return card.shot ? card.shot[parent.modelData] : "" }
                    onEditingFinished: card.commit(parent.modelData, text, card.shot[parent.modelData])
                }
            }
        }
    }
}
