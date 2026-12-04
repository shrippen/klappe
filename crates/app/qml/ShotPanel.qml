import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData
import "ProjectData.js" as ProjectData
import "ShotData.js" as ShotData
import "TrackData.js" as TrackData

// The shots of the plan, as storyboard tiles or as a table (D-05), and under them the selected
// shot: the camera view (LH-36) and its fields, edited in place (LH-71). Every change is one
// undo step; a field left unchanged edits nothing.
//
//  [Neuer Shot] [Kopieren] [Löschen] […]   (rare commands in the menu; the row wraps)
//  14 INT. LEUCHTTURM …                    the scene (D-49)
//  [Kacheln|Tabelle] [Schnitt|Drehreihenfolge]
//  ┌ tiles or table ─────────────────┐
//  └─────────────────────────────────┘
//  Shot 12.3: the fields first, then the picture, smaller
Item {
    id: panel

    required property var texts
    required property var controller
    property var shot: null
    /// The scene on view, { number, heading, locationName, synopsis }, or null (D-49).
    property var scene: null

    /// What the list shows: "tiles" or "table"; and in which order: "cut" or "shooting" (LH-72).
    property string view: "tiles"
    property string order: "cut"
    /// The table shows the long description as a second line under the selected shot (LH-112).
    property bool descriptionOpen: false
    signal viewPicked(string view)
    signal orderPicked(string order)

    readonly property var views: ["tiles", "table"]
    readonly property var orders: ["cut", "shooting"]

    // The shots in the chosen order, each with its lens as shown.
    readonly property var listed: {
        const rows = order === "shooting" ? ShotData.ofShooting(controller.shotsShootingJson) : ShotData.of(controller.shotsJson)
        return rows.map(s => Object.assign({}, s, { lens_label: lensLabel(s), image_url: imageUrl(s) }))
    }

    // The storyboard picture of a row as a URL (LH-74); empty for none.
    function imageUrl(row) {
        if (!row.image || typeof controller.projectFileUrl !== "function") {
            return ""
        }
        return controller.projectFileUrl(row.image)
    }

    // A new shot asks for its short name and description first (LH-110); the shot is made
    // with them on OK or Enter, and Esc makes none.
    function newShot() {
        newShotDialog.ask()
    }

    // A command of the palette that needs a dialog of this area (ShotCommands): "new", "delete"
    // or "image"; the last two only with a shot on view.
    function ask(what) {
        if (what === "new") {
            newShot()
            return
        }
        if (!shot) {
            return
        }
        if (what === "delete") {
            confirmDelete.open()
            return
        }
        if (what === "image") {
            imageDialog.open()
        }
    }

    // Cameras of the plan (the timeline's camera tracks), for the camera chooser.
    readonly property var cameras: TrackData.of(controller.tracksJson).filter(t => t.kind === "camera")

    // Figures of the plan, for the follow chooser.
    readonly property var figures: TrackData.of(controller.tracksJson).filter(t => t.kind === "figure")

    // The characters the 180° axis runs between: {a, b, own}, or null (LH-40).
    readonly property var axis: ChoiceData.of(controller.choicesJson).axis

    // Counts refused values; the fields' text bindings read it, so they snap back to the model.
    property int refused: 0

    // The shot's own lens as text; empty if it follows its camera.
    readonly property string ownLens: shot && shot.own_lens_mm !== null ? texts.num(shot.own_lens_mm, 1) : ""

    // The camera's marks state a lens: they give the shot's, a span for a zoom (LH-33).
    readonly property bool lensMarked: !!shot && shot.lens_from_marks
    readonly property string markedLens: shot ? lensLabel(shot) : ""

    // The lens of a shot at its start, a span for a zoom.
    function lensLabel(row) {
        if (row.lens_to_mm === null) {
            return texts.t("camera.lensValue", { lens: texts.num(row.lens_mm, 1) })
        }
        return texts.t("shot.lensSpan", { from: texts.num(row.lens_mm, 1), to: texts.num(row.lens_to_mm, 1) })
    }

    // Sends `value` of the selected shot unless it is what the field showed.
    function commit(field, value, shown) {
        if (value === shown) {
            return
        }
        send(shot.id, field, value)
    }

    // Sets one end of the axis to the figure `id`; the other end stays.
    function setAxisEnd(end, id) {
        const pair = axis ? { a: axis.a, b: axis.b } : { a: "", b: "" }
        pair[end] = id
        if (!controller.setAxis(pair.a, pair.b)) {
            refused++
        }
    }

    // Sends one field of shot `id`; a refusal resets the fields.
    function send(id, field, value) {
        if (!controller.editShot(id, field, value)) {
            refused++
        }
    }

    // Couples the shot's camera to the figure `id`, or lets it go with an empty id.
    function follow(id) {
        if (id === shot.follows) {
            return
        }
        if (!controller.setFollow(shot.camera, id)) {
            refused++
        }
    }

    readonly property var sizes: ChoiceData.of(controller.choicesJson).size
    readonly property var angles: ChoiceData.of(controller.choicesJson).angle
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
    readonly property var movements: ChoiceData.of(controller.choicesJson).movement

    // New, copy, version, renumber and delete a shot (LH-70, LH-76). "New" takes the camera selected in the plan, else
    // the selected shot's. Key S is "new"; deleting asks first.
    Flow {
        id: bar
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        KanteToolButton {
            objectName: "newShotButton"
            text: panel.texts.t("shot.new")
            onClicked: panel.newShot()
        }
        KanteToolButton {
            objectName: "copyShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.copy")
            onClicked: panel.controller.copyShot(panel.shot.id)
        }
        KanteToolButton {
            objectName: "deleteShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.delete")
            onClicked: confirmDelete.open()
        }
        // The rare commands (D-49).
        KanteToolButton {
            id: moreButton
            objectName: "moreShotButton"
            display: QQC2.AbstractButton.IconOnly
            icon.name: "overflow-menu"
            text: panel.texts.t("shot.more")
            Accessible.name: text
            onClicked: moreMenu.popup(moreButton, 0, moreButton.height)
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        }
    }

    QQC2.Menu {
        id: moreMenu
        objectName: "moreShotMenu"
        KantePopupSkin { popup: moreMenu }

        KanteMenuItem {
            objectName: "versionShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.version")
            onTriggered: panel.controller.versionShot(panel.shot.id)
        }
        KanteMenuItem {
            objectName: "renumberShotsButton"
            text: panel.texts.t("shot.renumber")
            onTriggered: panel.controller.renumberShots()
        }
    }

    Shortcut {
        sequence: "S"
        enabled: panel.visible && panel.enabled && !!panel.controller.loaded
        onActivated: panel.newShot()
    }

    NewShotDialog {
        id: newShotDialog
        texts: panel.texts
        controller: panel.controller
        onRefused: panel.refused++
    }

    FileDialog {
        id: imageDialog
        objectName: "shotImageDialog"
        title: panel.texts.t("shot.imagePickTitle")
        nameFilters: [panel.texts.t("background.filter")]
        onAccepted: {
            if (panel.shot && !panel.controller.setShotImage(panel.shot.id, selectedFile.toString())) {
                panel.refused++
            }
        }
    }

    KanteDialog {
        id: confirmDelete
        objectName: "confirmDelete"

        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        destructive: true
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: panel.texts.t("remove.confirm")
        rejectText: panel.texts.t("form.cancel")
        title: panel.texts.t("shot.delete")
        onAccepted: panel.controller.deleteShot(panel.shot.id)

        QQC2.Label {
            width: parent ? parent.width : implicitWidth
            wrapMode: Text.WordWrap
            color: KanteStyle.textColor
            text: panel.shot ? panel.texts.t("shot.deleteAsk", { number: panel.shot.number }) : ""
        }
    }

    ColumnLayout {
        anchors.top: bar.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: Kirigami.Units.smallSpacing

        ShotSceneHead {
            objectName: "sceneHead"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            texts: panel.texts
            scene: panel.scene
        }

        // Wraps instead of widening the panel: the two switches need more than a narrow column.
        Flow {
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            KanteSegmented {
                objectName: "viewSwitch"
                model: panel.views.map(v => panel.texts.t("shots.view." + v))
                currentIndex: Math.max(0, panel.views.indexOf(panel.view))
                onActivated: index => panel.viewPicked(panel.views[index])
            }
            KanteSegmented {
                objectName: "orderSwitch"
                model: panel.orders.map(o => panel.texts.t("export.order." + o))
                currentIndex: Math.max(0, panel.orders.indexOf(panel.order))
                onActivated: index => panel.orderPicked(panel.orders[index])
            }
        }

        // The list takes what the details leave: about three tenths with a shot selected, so
        // the fields have room (D-49).
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: panel.height * 0.3

            ShotTiles {
                objectName: "shotTiles"
                anchors.fill: parent
                visible: panel.view === "tiles"
                texts: panel.texts
                shots: panel.listed
                controller: panel.controller
                selectedId: panel.shot ? panel.shot.id : ""
                onPicked: id => panel.controller.selectShot(id)
            }
            ShotTable {
                objectName: "shotTable"
                anchors.fill: parent
                visible: panel.view === "table"
                texts: panel.texts
                shots: panel.listed
                order: panel.order
                descriptionOpen: panel.descriptionOpen
                controller: panel.controller
                selectedId: panel.shot ? panel.shot.id : ""
                cameras: panel.cameras
                sizes: panel.sizes
                angles: panel.angles
                movements: panel.movements
                refused: panel.refused
                onPicked: id => panel.controller.selectShot(id)
                onEdited: (id, field, value) => panel.send(id, field, value)
            }
        }

        KanteEmptyState {
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            visible: panel.shot === null
            title: panel.texts.t("toggle.shot")
            text: panel.texts.t("shot.none")
        }

        QQC2.ScrollView {
            id: details
            objectName: "shotDetails"
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.fillHeight: true
            Layout.preferredHeight: panel.height * 0.7
            Layout.margins: Kirigami.Units.smallSpacing
            visible: panel.shot !== null
            contentWidth: availableWidth

            // Q3-02: a form taller than the card shows its scroll bar (a mouse without a wheel
            // drags it) and scrolls by key where the focused field leaves the key alone.
            QQC2.ScrollBar.vertical.policy: contentHeight > availableHeight ? QQC2.ScrollBar.AlwaysOn : QQC2.ScrollBar.AlwaysOff
            Keys.onPressed: event => {
                const flick = details.contentItem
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
                        text: panel.shot ? panel.texts.t("shot.title", { number: panel.shot.number }) : ""
                    }
                    KanteChip {
                        objectName: "cameraChip"
                        visible: panel.shot !== null && !!panel.shot.camera_color
                        interactive: false
                        chipColor: panel.shot && panel.shot.camera_color ? KanteStyle.labelColor(panel.shot.camera_color) : KanteStyle.textColor
                        text: panel.shot ? panel.shot.camera_label : ""
                    }
                    KanteChip {
                        objectName: "axisChip"
                        visible: panel.shot !== null && panel.shot.axis_jump
                        interactive: false
                        chipColor: KanteStyle.warningColor
                        iconName: "dialog-warning"
                        text: panel.texts.t("shot.axisJump")
                        // Names the shots on the other side of the axis (LH-41).
                        toolTip: panel.shot ? panel.texts.t("shot.axisAgainst", { shots: panel.shot.axis_against }) : ""
                    }
                }

                GridLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    columns: 2
                    columnSpacing: Kirigami.Units.largeSpacing
                    rowSpacing: Kirigami.Units.smallSpacing

                    KanteSectionLabel { text: panel.texts.t("field.number") }
                    KanteSectionLabel { text: panel.texts.t("field.camera") }
                    KanteTextField {
                        objectName: "numberField"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        text: { panel.refused; return panel.shot ? panel.shot.number : "" }
                        onEditingFinished: panel.commit("number", text, panel.shot.number)
                    }
                    KanteSearchCombo {
                        id: cameraBox
                        objectName: "cameraBox"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        // A version has the camera of its base (LH-76).
                        enabled: !!panel.shot && !panel.shot.is_version
                        model: panel.cameras.map(c => c.name)
                        onActivated: index => panel.commit("camera", panel.cameras[index].id, panel.shot.camera)
                    }
                    // A pick sets the index itself, which ends the binding; Binding keeps it.
                    Binding {
                        target: cameraBox
                        property: "currentIndex"
                        value: panel.shot ? panel.cameras.findIndex(c => c.id === panel.shot.camera) : -1
                    }
                }

                // Q3-02: the description stands right under number and camera, in view without scrolling.
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    spacing: Kirigami.Units.smallSpacing
                    KanteSectionLabel { text: panel.texts.t("field.description") }
                    KanteTextField {
                        objectName: "descriptionField"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        text: { panel.refused; return panel.shot ? panel.shot.description : "" }
                        onEditingFinished: panel.commit("description", text, panel.shot.description)
                    }
                }

                GridLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    columns: 2
                    columnSpacing: Kirigami.Units.largeSpacing
                    rowSpacing: Kirigami.Units.smallSpacing

                    KanteSectionLabel { text: panel.texts.t("field.size") }
                    KanteSectionLabel { text: panel.texts.t("field.movement") }
                    KanteComboBox {
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: panel.sizes.map(s => panel.texts.t("size." + s))
                        currentIndex: panel.shot ? panel.sizes.indexOf(panel.shot.size) : -1
                        onActivated: index => panel.commit("size", panel.sizes[index], panel.shot.size)
                    }
                    KanteComboBox {
                        objectName: "movementBox"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: panel.movements.map(m => panel.texts.t("movement." + m))
                        currentIndex: panel.shot ? panel.movements.indexOf(panel.shot.movement) : -1
                        onActivated: index => panel.commit("movement", panel.movements[index], panel.shot.movement)
                    }

                    KanteSectionLabel { text: panel.texts.t("field.perspective") }
                    KanteSectionLabel { text: panel.texts.t("field.lens") }
                    KanteComboBox {
                        objectName: "angleBox"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: panel.angles.map(a => panel.texts.t("angle." + a))
                        currentIndex: panel.shot ? panel.angles.indexOf(panel.shot.angle) : -1
                        onActivated: index => panel.commit("angle", panel.angles[index], panel.shot.angle)
                    }
                    // Empty: the shot follows its camera, whose lens is the hint. With lens marks the
                    // field only shows theirs.
                    KanteTextField {
                        objectName: "lensField"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        readOnly: panel.lensMarked
                        text: { panel.refused; return panel.lensMarked ? panel.markedLens : panel.ownLens }
                        placeholderText: panel.shot ? panel.texts.num(panel.shot.lens_mm, 1) : ""
                        inputMethodHints: Qt.ImhFormattedNumbersOnly
                        onEditingFinished: {
                            if (!readOnly) {
                                panel.commit("lens", text, panel.ownLens)
                            }
                        }
                    }

                    KanteSectionLabel { text: panel.texts.t("field.setup") }
                    KanteSectionLabel { text: panel.texts.t("field.follows") }
                    // "automatisch" computes the setup from camera, place and lens; a setup puts the
                    // shot with the first shot of that setup by hand (LH-77).
                    KanteComboBox {
                        objectName: "setupBox"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: [panel.texts.t("setup.auto")].concat(panel.setupChoices.map(c => panel.setupLabel(c)))
                        currentIndex: panel.shot ? panel.setupIndex() : -1
                        onActivated: index => panel.commit("setup", index === 0 ? "" : panel.setupChoices[index - 1].first_id, panel.ownSetup)
                    }
                    // The shot's camera follows a figure, keeping distance and angle (LH-37).
                    // Index 0 is "none"; the figures come after it.
                    KanteSearchCombo {
                        id: followBox
                        objectName: "followBox"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        model: [panel.texts.t("follows.none")].concat(panel.figures.map(f => f.name))
                        onActivated: index => panel.follow(index === 0 ? "" : panel.figures[index - 1].id)
                    }
                    Binding {
                        target: followBox
                        property: "currentIndex"
                        value: { panel.refused; return panel.shot ? 1 + panel.figures.findIndex(f => f.id === panel.shot.follows) : -1 }
                    }
                }

                QQC2.Label {
                    objectName: "setupHint"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    visible: !!panel.shot && !!panel.shot.setup_lost
                    wrapMode: Text.WordWrap
                    color: KanteStyle.mutedTextColor
                    text: panel.shot ? panel.texts.t("shot.setupGone", { setup: panel.shot.setup }) : ""
                }

                QQC2.Label {
                    objectName: "lensHint"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    visible: panel.lensMarked
                    wrapMode: Text.WordWrap
                    color: KanteStyle.mutedTextColor
                    text: panel.texts.t("shot.lensFromMarks")
                }

                // What the camera's marks do during a shot without a movement of its own (LH-33);
                // the button takes it over.
                RowLayout {
                    objectName: "movementHintRow"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    visible: panel.shot !== null && !!panel.shot.movement_hint
                    spacing: Kirigami.Units.smallSpacing

                    QQC2.Label {
                        objectName: "movementHint"
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: KanteStyle.mutedTextColor
                        text: panel.shot && panel.shot.movement_hint
                              ? panel.texts.t("shot.movementHint", { movement: panel.texts.t("movement." + panel.shot.movement_hint) })
                              : ""
                    }
                    KanteButton {
                        objectName: "movementTake"
                        text: panel.texts.t("form.apply")
                        onClicked: panel.commit("movement", panel.shot.movement_hint, panel.shot.movement)
                    }
                }

                // The 180° axis between two figures; the warning above refers to it (LH-40).
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    spacing: Kirigami.Units.smallSpacing
                    KanteSectionLabel { text: panel.texts.t("field.axis") }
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
                                model: panel.figures.map(f => f.name)
                                onActivated: index => panel.setAxisEnd(modelData, panel.figures[index].id)
                                Binding {
                                    target: axisBox
                                    property: "currentIndex"
                                    value: { panel.refused; return panel.axis ? panel.figures.findIndex(f => f.id === panel.axis[axisBox.modelData]) : -1 }
                                }
                            }
                        }
                    }
                    KanteButton {
                        objectName: "axisAuto"
                        enabled: !!panel.axis && panel.axis.own
                        text: panel.texts.t("axis.auto")
                        onClicked: panel.controller.setAxis("", "")
                    }
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    spacing: Kirigami.Units.smallSpacing
                    KanteSectionLabel { text: panel.texts.t("field.shortName") }
                    KanteTextField {
                        objectName: "shortNameField"
                        Layout.fillWidth: true
                        Layout.minimumWidth: 0
                        text: { panel.refused; return panel.shot && panel.shot.short_name ? panel.shot.short_name : "" }
                        onEditingFinished: panel.commit("short_name", text, panel.shot.short_name)
                    }
                }

                // The effect and the project's checklist of what the shot needs (LH-124, D-55).
                ShotVfx {
                    objectName: "shotVfx"
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    texts: panel.texts
                    controller: panel.controller
                    shot: panel.shot
                    points: ProjectData.of(panel.controller.projectJson).vfx
                    refused: panel.refused
                    onEffectEdited: text => panel.send(panel.shot.id, "vfx_effect", text)
                    onTurnedDown: panel.refused++
                }

                // Of the selected shot's camera, under the fields and smaller (D-49).
                CameraView {
                    objectName: "cameraView"
                    Layout.fillWidth: true
                    Layout.maximumHeight: Kirigami.Units.gridUnit * 9
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    texts: panel.texts
                    controller: panel.controller
                }

                // The storyboard picture (LH-74): a file of the project, shown here, in the tile
                // and in the table.
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: Kirigami.Units.largeSpacing
                    Layout.rightMargin: Kirigami.Units.largeSpacing
                    spacing: Kirigami.Units.smallSpacing
                    KanteSectionLabel { text: panel.texts.t("field.image") }
                    Image {
                        objectName: "shotImage"
                        Layout.fillWidth: true
                        Layout.preferredHeight: visible ? Kirigami.Units.gridUnit * 5 : 0
                        visible: !!panel.shot && !!panel.shot.image_url
                        source: panel.shot && panel.shot.image_url ? panel.shot.image_url : ""
                        fillMode: Image.PreserveAspectFit
                        sourceSize.width: Kirigami.Units.gridUnit * 24
                    }
                    // Wraps: three buttons side by side are wider than a narrow column.
                    Flow {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing
                        KanteButton {
                            objectName: "shotImagePick"
                            text: panel.texts.t("shot.imagePick")
                            onClicked: imageDialog.open()
                        }
                        KanteButton {
                            objectName: "shotStill"
                            enabled: !!panel.shot
                            text: panel.texts.t("shot.still")
                            onClicked: {
                                if (!panel.controller.shotStill(panel.shot.id)) {
                                    panel.refused++
                                }
                            }
                        }
                        KanteButton {
                            objectName: "shotImageRemove"
                            enabled: !!panel.shot && !!panel.shot.image
                            text: panel.texts.t("shot.imageRemove")
                            onClicked: {
                                if (!panel.controller.setShotImage(panel.shot.id, "")) {
                                    panel.refused++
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
                        KanteSectionLabel { text: panel.texts.t("field." + parent.modelData) }
                        KanteTextField {
                            Layout.fillWidth: true
                            Layout.minimumWidth: 0
                            text: { panel.refused; return panel.shot ? panel.shot[parent.modelData] : "" }
                            onEditingFinished: panel.commit(parent.modelData, text, panel.shot[parent.modelData])
                        }
                    }
                }
            }
        }
    }
}
