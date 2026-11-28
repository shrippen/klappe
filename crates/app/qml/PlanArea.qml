import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// The floor plan: Stellprobe's display list drawn by KanteShapeCanvas (no geometry here,
// agent.md), with a tooltip for what the pointer is over (round 2, design 4). The drawing
// tools (PlanTools) pass clicks and drags on as they come, in metres; the controller edits.
Item {
    id: area

    required property var texts
    required property var controller

    readonly property var plan: controller.planJson ? JSON.parse(controller.planJson) : null
    /// The tool of PlanTools: select, wall, object, figure, camera, light, scale, measure, note, image, line,
    /// arrow, rect, ellipse or area.
    property string tool: "select"
    /// The small pictures of what the cameras see, beside their bodies (LH-113).
    property bool cameraViews: true
    /// What the next click of the tool does (LH-101, PlanTools `hint`); empty for none.
    property string toolHint: ""
    /// The hint line: what a key armed for the next click does, else the tool's hint.
    readonly property string shownHint: {
        if (controller.armed) {
            return texts.t("arm.hint." + controller.armed)
        }
        // The sketch pen draws on the plan only: in 3D its drag does nothing.
        if (free && tool === "sketch") {
            return ""
        }
        return tool === "select" ? "" : toolHint
    }
    /// Escape, with nothing else to end, goes back to the select tool (LH-101).
    signal selectToolRequested()
    /// The grid drawn and snapped to, in metres: the one `gridName` names in `choicesJson`.
    readonly property real gridStepM: {
        const grids = controller.choicesJson ? (JSON.parse(controller.choicesJson).grid || []) : []
        const grid = grids.find(g => g.id === controller.gridName)
        return grid ? grid.step_m : 1
    }
    /// What the canvas draws: the chosen grid, or 1 m while that is too fine for the zoom (it
    /// would not show at all, and an overview of a large set would have no grid).
    readonly property real drawnGridM: gridStepM * canvas.zoom >= KanteStyle.unit(minGridGapUnits) ? gridStepM : 1
    /// The grid is drawn (D-48); the window keeps it. Snapping goes on either way.
    property bool gridShown: true
    signal gridToggled(bool shown)
    /// Wall lengths outside the build mode (D-48); the window keeps it. `lengthsLocked`: the
    /// build mode, which shows them always.
    property bool lengthsShown: false
    property bool lengthsLocked: false
    signal lengthsToggled(bool shown)
    /// What the floating columns leave free at the top right (the layers button) and along the
    /// bottom (the scale bar and the zoom cluster), in px: the window keeps them clear.
    /// What the floating columns and their grips take at the left and right edge, in px: what
    /// stands at those edges (the hint, the notices) and the cards of the tools move clear of them.
    property real leftInset: 0
    property real rightInset: 0
    readonly property real topBand: layers.implicitHeight + 2 * Kirigami.Units.largeSpacing
    readonly property real bottomBand: controls.band
    /// Smallest gap between grid lines on screen, as `KanteShapeCanvas` hides closer ones.
    readonly property int minGridGapUnits: 6
    property string tipKey: ""
    property bool dragging: false
    /// Escape aborted the drag in progress; the canvas goes on reporting until release.
    property bool dragAborted: false
    property point tipAt: Qt.point(0, 0)
    /// The 3D view shows instead of the plan (J).
    readonly property bool free: controller.viewFree === true
    /// The overview (`projectJson`) parsed; null without a project.
    readonly property var project: controller.loaded && controller.projectJson ? ProjectData.of(controller.projectJson) : null
    /// The scene on view has no plan yet (D-17): { number } or null.
    readonly property var planless: {
        if (!project || !controller.sceneId || project.plans.length > 0) {
            return null
        }
        return project.scenes.find(s => s.id === controller.sceneId) || null
    }
    /// The empty state or the notice asks the project dialog for a new location (D-21).
    signal newLocationRequested(string name, string place)

    KanteEmptyState {
        anchors.centerIn: parent
        width: Math.min(parent.width, Kirigami.Units.gridUnit * 24)
        visible: !area.controller.loaded
        title: area.texts.t("empty.title")
        text: area.texts.t("empty.text")
    }

    PlanNotices {
        anchors.fill: parent
        z: 1
        texts: area.texts
        controller: area.controller
        project: area.project
        planless: area.planless
        leftInset: area.leftInset
        rightInset: area.rightInset
        onNewLocationRequested: (name, place) => area.newLocationRequested(name, place)
    }

    KanteShapeCanvas {
        id: canvas
        objectName: "planCanvas"
        anchors.fill: parent
        visible: area.plan !== null && !area.free && area.planless === null
        contentWidth: area.plan ? area.plan.width : 1
        contentHeight: area.plan ? area.plan.depth : 1
        gridStep: area.gridShown ? area.drawnGridM : 0
        // D-48: names and measures read over cones and walls.
        captionHalo: true
        shapes: area.plan ? area.plan.shapes : []
        accessibleName: area.texts.t("app.module")
        // A left drag always edits: the select tool moves what it grabbed, or on empty ground
        // pulls up a box to select in. The view pans with the middle button and with space.
        editing: true

        onShapeHovered: (key, x, y) => {
            area.tipKey = key
            area.tipAt = canvas.mapFromModel(x, y)
        }
        onShapeClicked: (key, x, y) => {
            // Only a click that selects opens the card again.
            if (area.tool === "select") {
                selection.dismissed = false
            }
            // The image tool asks for the file once its layer is open.
            if (area.controller.place(x, y) && area.tool === "image") {
                area.askImage(x, y)
            }
        }
        // The click before it selected the note or the bend; the double click edits the note's
        // text, or takes the bend out of its way (LH-21).
        onShapeDoubleClicked: (key, x, y) => {
            if (area.tool !== "select") {
                return
            }
            if (key.indexOf("note:") === 0) {
                area.controller.editSelectedNote()
            }
            if (area.isBend(key)) {
                area.controller.removeSelected()
            }
        }
        onShapeDragged: (key, fromX, fromY, x, y, done) => {
            if (area.dragAborted) {
                area.dragAborted = done ? false : true
                area.dragging = false
                return
            }
            area.dragging = !done
            // The sketch pen collects the pointer's places into one stroke (LH-120).
            if (area.tool === "sketch") {
                area.controller.sketchDrag(fromX, fromY, x, y, done)
                return
            }
            area.controller.drag(fromX, fromY, x, y, done)
        }
    }

    // What each camera in view sees, small, beside its body (LH-113).
    CameraThumbs {
        objectName: "cameraThumbs"
        anchors.fill: canvas
        visible: area.cameraViews && canvas.visible
        texts: area.texts
        controller: area.controller
        canvas: canvas
    }

    // The free 3D view (LH-94) fills the plan's place; its clicks and drags go through the same
    // controller as the plan's.
    FreeView {
        id: freeView
        objectName: "freeView"
        anchors.fill: parent
        visible: area.free && area.plan !== null
        cardsLift: hintLine.cardsHeight > 0 ? hintLine.cardsHeight + Kirigami.Units.largeSpacing : 0
        texts: area.texts
        controller: area.controller
    }

    /// Zooms about the middle of the view: "in", "out" or "fit" (the whole plan).
    readonly property real zoomStep: 1.25
    function zoomBy(how) {
        if (area.free) {
            freeView.zoomBy(how)
            return
        }
        switch (how) {
        case "in": canvas.zoom *= zoomStep; break
        case "out": canvas.zoom /= zoomStep; break
        case "fit": canvas.fit(); break
        }
    }

    // Image tool (LH-18): the file the click is to place, in the formats the background takes.
    // Made on the first click: a dialog that exists takes the keyboard focus of the plan's fields.
    property point imageAt: Qt.point(0, 0)
    Component {
        id: imageDialogComponent
        FileDialog {
            title: area.texts.t("image.pick")
            nameFilters: [area.texts.t("background.filter")]
            onAccepted: area.controller.addImage(selectedFile.toString(), area.imageAt.x, area.imageAt.y)
        }
    }
    property var imageDialog: null
    function askImage(x, y) {
        imageAt = Qt.point(x, y)
        if (!imageDialog) {
            imageDialog = imageDialogComponent.createObject(area, { objectName: "imageDialog" })
        }
        imageDialog.open()
    }

    // A file dragged in from the file manager lands where it is dropped, as the image tool
    // places one (LH-18): the first one in a format the background takes. A locked layer refuses
    // it in the controller, with the usual line in the status.
    readonly property var imageExtensions: ["png", "jpg", "jpeg"]
    function imageIn(urls) {
        const isImage = url => area.imageExtensions.indexOf(String(url).split(".").pop().toLowerCase()) >= 0
        return urls.map(String).find(isImage)
    }
    // Places the image of `urls` at (`x`, `y`), in the canvas's pixels; false when there is none.
    function dropImage(urls, x, y) {
        const file = area.imageIn(urls)
        if (file === undefined) {
            return false
        }
        const at = canvas.mapToModel(x, y)
        area.controller.addImage(file, at.x, at.y)
        return true
    }
    DropArea {
        id: imageDrop
        objectName: "imageDrop"
        anchors.fill: canvas
        enabled: canvas.visible
        onEntered: event => { event.accepted = event.hasUrls && area.imageIn(event.urls) !== undefined }
        onDropped: event => {
            if (event.hasUrls && area.dropImage(event.urls, event.x, event.y)) {
                event.accept()
            }
        }
    }

    // The scale bar and the zoom cluster (D-48); the 3D view has its own zoom.
    PlanControls {
        id: controls
        objectName: "planControls"
        anchors.fill: parent
        visible: canvas.visible
        texts: area.texts
        controller: area.controller
        zoom: canvas.zoom
        gridShown: area.gridShown
        onZoomRequested: how => area.zoomBy(how)
        onGridToggled: shown => area.gridToggled(shown)
        lengthsShown: area.lengthsShown
        lengthsLocked: area.lengthsLocked
        onLengthsToggled: shown => area.lengthsToggled(shown)
    }

    // Locked layers at the top edge (D-50): a click opens the layers' list.
    PlanLocks {
        objectName: "planLocks"
        anchors.top: parent.top
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.topMargin: Kirigami.Units.largeSpacing
        texts: area.texts
        controller: area.controller
        onClicked: layers.open()
    }

    LayerPopover {
        id: layers
        objectName: "layerPopover"
        anchors.top: parent.top
        anchors.right: parent.right
        anchors.margins: Kirigami.Units.largeSpacing
        texts: area.texts
        controller: area.controller
    }

    // Shift at the press extends the selection (a click, a box or a lasso adds to it, a click
    // on a member takes it out); Ctrl makes the drag on empty ground a lasso. The canvas reports
    // no modifiers; this handler lies above it, only looks, and leaves the press to it.
    Item {
        anchors.fill: parent
        // Where the mouse pointer is: the card of the selection keeps clear of it.
        HoverHandler { id: pointerSpy }
        PointHandler {
            acceptedButtons: Qt.LeftButton
            onActiveChanged: {
                if (active) {
                    area.controller.extendSelection = (point.modifiers & Qt.ShiftModifier) !== 0
                    area.controller.lassoSelection = (point.modifiers & Qt.ControlModifier) !== 0
                }
            }
        }
        // Right click: the context menu (LH-100).
        TapHandler {
            acceptedButtons: Qt.RightButton
            onTapped: eventPoint => area.openMenuOn(eventPoint.position)
        }
        // Measure tool, first point set: the pointer is the other end, the controller draws.
        HoverHandler {
            enabled: area.tool === "measure" && area.controller.measuring
            onPointChanged: {
                const m = canvas.mapToModel(point.position.x, point.position.y)
                area.controller.hover(m.x, m.y)
            }
        }
    }

    // The context menu (LH-100). A click selects what is under the pointer first, as a left
    // click does; the Menu key and Shift+F10 take the selection as it is and open at the pointer,
    // or the middle of the view.
    PlanContextMenu {
        id: contextMenu
        objectName: "contextMenu"
        texts: area.texts
        controller: area.controller
        turnStepDeg: area.turnStepDeg
        onFitRequested: area.zoomBy("fit")
    }
    function openMenu(at) {
        if (!area.free && area.controller.loaded) {
            contextMenu.popup(area, at.x, at.y)
        }
    }
    function openMenuOn(at) {
        if (area.free || !area.controller.loaded) {
            return
        }
        const m = canvas.mapToModel(at.x, at.y)
        area.controller.selectAt(m.x, m.y)
        area.openMenu(at)
    }
    Shortcut {
        sequences: ["Menu", "Shift+F10"]
        enabled: !area.free && area.controller.loaded && canvas.activeFocus
        onActivated: area.openMenu(pointerSpy.hovered ? pointerSpy.point.position : Qt.point(area.width / 2, area.height / 2))
    }

    // The hint line (LH-101, LH-122): what the next click of the tool does.
    KanteCard {
        id: hintLine
        objectName: "hintLine"
        visible: area.shownHint !== ""
        anchors.left: parent.left
        anchors.bottom: parent.bottom
        anchors.margins: Kirigami.Units.largeSpacing
        anchors.leftMargin: Kirigami.Units.largeSpacing + area.leftInset
        // The cards of the tools lie at the bottom, in the middle, and the 3D view's label at
        // the left: the hint stands above them.
        anchors.bottomMargin: Kirigami.Units.largeSpacing + freeView.cardsLift + (area.free ? freeView.throughHeight : 0)
            + (controls.visible ? controls.band - Kirigami.Units.largeSpacing : 0)
        readonly property real cardsHeight: Math.max(lengthCard.visible ? lengthCard.height : 0,
                                                     noteCard.visible ? noteCard.height : 0,
                                                     measureCard.visible ? measureCard.height : 0)
        implicitWidth: Math.min(hintLabel.implicitWidth, (area.width - area.leftInset - area.rightInset) / 2) + Kirigami.Units.largeSpacing * 2
        implicitHeight: hintLabel.implicitHeight + Kirigami.Units.largeSpacing * 2

        QQC2.Label {
            id: hintLabel
            objectName: "hintLabel"
            anchors.fill: parent
            anchors.margins: Kirigami.Units.largeSpacing
            wrapMode: Text.WordWrap
            color: KanteStyle.textColor
            text: area.shownHint
        }
    }

    // Scale tool, two points picked: the length between them. Enter sets the scale, Escape
    // drops the points (it drops them while the field has the focus, too).
    readonly property bool asksLength: area.tool === "scale" && controller.scalePoints === 2
    KanteCard {
        id: lengthCard
        objectName: "lengthCard"
        visible: area.asksLength
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.horizontalCenterOffset: (area.leftInset - area.rightInset) / 2
        // Above the plan's controls at the bottom, like the hint line.
        anchors.bottomMargin: Kirigami.Units.largeSpacing + (controls.visible ? controls.band - Kirigami.Units.largeSpacing : 0)
        implicitWidth: lengthRow.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: lengthRow.implicitHeight + Kirigami.Units.largeSpacing * 2

        RowLayout {
            id: lengthRow
            anchors.centerIn: parent
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: area.texts.t("scale.distance") }
            KanteTextField {
                id: lengthField
                objectName: "lengthField"
                Accessible.name: area.texts.t("scale.distance")
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                onTextChanged: invalid = false
                onAccepted: area.setScale()
                Keys.onEscapePressed: area.controller.cancelScale()
            }
            KanteButton {
                text: area.texts.t("scale.apply")
                onClicked: area.setScale()
            }
        }
    }

    // Note tool, or F2 on a selected note: the text of the note. Enter sets it, Escape drops
    // the question; a blank text is refused.
    KanteCard {
        id: noteCard
        objectName: "noteCard"
        visible: area.controller.asksNote
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.horizontalCenterOffset: (area.leftInset - area.rightInset) / 2
        // Above the plan's controls at the bottom, like the hint line.
        anchors.bottomMargin: Kirigami.Units.largeSpacing + (controls.visible ? controls.band - Kirigami.Units.largeSpacing : 0)
        implicitWidth: noteRow.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: noteRow.implicitHeight + Kirigami.Units.largeSpacing * 2

        RowLayout {
            id: noteRow
            anchors.centerIn: parent
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: area.texts.t("note.text") }
            KanteTextField {
                id: noteField
                objectName: "noteField"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 18
                Accessible.name: area.texts.t("note.text")
                onTextChanged: invalid = false
                onAccepted: area.setNote()
                Keys.onEscapePressed: area.controller.cancelNote()
            }
            KanteButton {
                objectName: "noteApply"
                text: area.texts.t("note.apply")
                onClicked: area.setNote()
            }
        }
    }

    // The card of the selection, beside the element (D-04, D-46): an object's size, a camera's lens,
    // a mark's pose and pause, a lamp's, a drawing's and an image's fields; "More" opens the rest.
    // Not in 3D.
    SelectionCard {
        id: selection
        objectName: "selectionCard"
        texts: area.texts
        controller: area.controller
        canvas: canvas
        free: freeView.visible
        pointer: pointerSpy.point.position
        pointerOver: pointerSpy.hovered
    }

    // The card goes with the tool (Q1-04).
    onToolChanged: selection.dismissed = true

    Connections {
        target: area.controller
        function onAsksNoteChanged() {
            if (!area.controller.asksNote) {
                return
            }
            noteField.text = area.controller.noteText
            noteField.forceActiveFocus()
            noteField.selectAll()
        }
    }

    /// The selected object's card takes the height (LH-93). In 3D there is no card.
    function focusHeight() {
        selection.focusHeight()
    }

    /// The keyboard goes to the plan (or the 3D view), as after a click on it (DB-63).
    function focusCanvas() {
        (area.free ? freeView : canvas).forceActiveFocus()
    }

    function setNote() {
        if (!controller.commitNote(noteField.text)) {
            noteField.invalid = true
        }
    }

    // Maßfeld (LH-95): Enter on the plan or in 3D opens an empty field: the length of the wall
    // being drawn, the width and depth of the room being drawn (`5;4`), else the height of the
    // selected object or wall. Enter applies, Escape closes. With nothing to apply it to, it
    // does not open.
    readonly property bool wallDrag: area.tool === "wall" && (area.dragging || freeView.dragging)
    readonly property bool roomDrag: area.tool === "room" && (area.dragging || freeView.dragging)
    readonly property string measureKind: {
        if (wallDrag) {
            return "length"
        }
        if (roomDrag) {
            return "room"
        }
        return /^(object|wall):/.test(controller.selectedKey) ? "height" : ""
    }
    // What the open field applies, fixed when it opens: empty while closed.
    property string asksMeasure: ""

    KanteCard {
        id: measureCard
        objectName: "measureCard"
        visible: area.asksMeasure !== ""
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.horizontalCenterOffset: (area.leftInset - area.rightInset) / 2
        // Above the plan's controls at the bottom, like the hint line.
        anchors.bottomMargin: Kirigami.Units.largeSpacing + (controls.visible ? controls.band - Kirigami.Units.largeSpacing : 0)
        implicitWidth: measureRow.implicitWidth + Kirigami.Units.largeSpacing * 2
        implicitHeight: measureRow.implicitHeight + Kirigami.Units.largeSpacing * 2

        RowLayout {
            id: measureRow
            anchors.centerIn: parent
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: area.asksMeasure === "" ? "" : area.texts.t("measure." + area.asksMeasure) }
            KanteTextField {
                id: measureField
                objectName: "measureField"
                Accessible.name: area.texts.t("measure." + (area.asksMeasure || "height"))
                inputMethodHints: Qt.ImhFormattedNumbersOnly
                onTextChanged: invalid = false
                onAccepted: area.applyMeasure()
                onActiveFocusChanged: {
                    if (!activeFocus) {
                        area.closeMeasure()
                    }
                }
                Keys.onEscapePressed: area.closeMeasure()
            }
        }
    }

    // Enter, not a digit, opens it: 1 to 4 pick the mode and 0 fits the plan.
    Shortcut {
        sequences: ["Return", "Enter"]
        enabled: area.measureKind !== "" && area.asksMeasure === "" && !area.drawsArea && (canvas.activeFocus || freeView.activeFocus)
        onActivated: area.openMeasure()
    }

    onWallDragChanged: {
        if (!wallDrag && asksMeasure === "length") {
            closeMeasure()
        }
    }

    onRoomDragChanged: {
        if (!roomDrag && asksMeasure === "room") {
            closeMeasure()
        }
    }

    function openMeasure() {
        asksMeasure = measureKind
        measureField.text = ""
        measureField.forceActiveFocus()
    }

    function closeMeasure() {
        if (asksMeasure === "") {
            return
        }
        const had = measureField.activeFocus
        asksMeasure = ""
        measureField.text = ""
        if (had) {
            (area.free ? freeView : canvas).forceActiveFocus()
        }
    }

    function applyMeasure() {
        if (!controller.typeMeasure(measureField.text)) {
            measureField.invalid = true
            return
        }
        closeMeasure()
    }

    onAsksLengthChanged: {
        lengthField.text = ""
        if (asksLength) {
            lengthField.forceActiveFocus()
        }
    }

    function setScale() {
        if (!controller.calibrate(lengthField.text)) {
            lengthField.invalid = true
        }
    }

    Shortcut {
        sequence: "Escape"
        enabled: area.tool === "scale" && area.controller.scalePoints > 0 && !area.dragging && !area.controller.armed
        onActivated: area.controller.cancelScale()
    }

    // Measure tool: Escape drops the measurement.
    Shortcut {
        sequence: "Escape"
        enabled: area.tool === "measure" && area.controller.measuring && !area.dragging && !area.controller.armed
        onActivated: area.controller.cancelMeasure()
    }

    // Area and free form tools: Enter closes the outline, Escape drops it (once its points are
    // there).
    readonly property bool drawsArea: (area.tool === "area" || area.tool === "freeform")
        && controller.areaPoints > 0 && !area.dragging
    Shortcut {
        sequence: "Escape"
        enabled: area.drawsArea && !area.controller.armed
        onActivated: area.controller.cancelArea()
    }
    Shortcut {
        sequences: ["Return", "Enter"]
        enabled: area.drawsArea
        onActivated: area.controller.finishArea()
    }

    // Escape drops the drag in progress; only then, so it stays free for dialogs.
    Shortcut {
        sequence: "Escape"
        enabled: area.dragging
        onActivated: {
            area.dragAborted = true
            area.dragging = false
            area.controller.cancelDrag()
        }
    }

    // Escape ends what a key armed for the next click (LH-104, LH-105, LH-109). It comes first:
    // the Escapes of scale, measure and area wait until it has been pressed, so at most one is
    // enabled at a time (the drag's and the fields' have `!dragging` or the field's focus).
    Shortcut {
        sequence: "Escape"
        enabled: !!area.controller.armed && !area.dragging && !area.textFocused && !selection.typing
        onActivated: area.controller.cancelArm()
    }

    // Escape clears the selection, which closes its card (Q1-04). Not while a drag, a measure,
    // a scale or an outline has its own Escape, and not in a text field anywhere in the window
    // (a cell of the shot table; the card's fields leave the field first).
    readonly property Item focused: Window.window ? Window.window.activeFocusItem : null
    readonly property bool textFocused: !!area.focused && area.focused.cursorPosition !== undefined
    // Something has an Escape of its own: a drag, an armed click (first, above), an outline, the
    // points of a scale or a measure.
    readonly property bool escBusy: area.dragging || freeView.dragging || area.drawsArea || !!area.controller.armed
        || (area.tool === "scale" && area.controller.scalePoints > 0)
        || (area.tool === "measure" && area.controller.measuring)
    // LH-101: Escape ends the operation, then the tool goes back to select, then the selection goes.
    Shortcut {
        sequence: "Escape"
        enabled: area.hasSelection && !area.textFocused && !area.escBusy && area.tool === "select"
        onActivated: area.controller.clearSelection()
    }
    Shortcut {
        sequence: "Escape"
        enabled: area.controller.loaded && area.tool !== "select" && !area.textFocused && !area.escBusy
        onActivated: area.selectToolRequested()
    }

    // Keys for the selection: Delete removes it, R and Shift+R turn it by 15 degrees (several
    // turn about their middle), Ctrl+D copies it, G makes its way straight.
    readonly property real turnStepDeg: 15
    // Not while a length is typed: Delete there edits the text.
    readonly property bool hasSelection: (!!controller.selectedKey || controller.selectedCount > 0) && !lengthField.activeFocus && !noteField.activeFocus && !measureField.activeFocus
        && !selection.typing
    Shortcut {
        sequence: "Delete"
        enabled: area.hasSelection
        onActivated: area.controller.removeSelected()
    }
    Shortcut {
        sequence: "Ctrl+D"
        enabled: area.hasSelection
        onActivated: area.controller.duplicateSelected()
    }
    Shortcut {
        sequence: "F2"
        enabled: area.hasSelection && area.controller.selectedKey.indexOf("note:") === 0
        onActivated: area.controller.editSelectedNote()
    }
    Shortcut {
        sequence: "G"
        enabled: area.hasSelection
        onActivated: area.controller.straightenSelected()
    }
    Shortcut {
        sequence: "R"
        enabled: area.hasSelection
        onActivated: area.controller.turnSelected(area.turnStepDeg)
    }
    Shortcut {
        sequence: "Shift+R"
        enabled: area.hasSelection
        onActivated: area.controller.turnSelected(-area.turnStepDeg)
    }

    // The arrow keys move the selected way by a grid step (LH-107). Only with a grip of a way
    // selected: else they pan the plan (Kante).
    readonly property bool wayKeys: area.hasSelection && canvas.activeFocus && !area.dragging
        && /^(figure|camera)via:/.test(controller.selectedKey)
    Shortcut {
        sequence: "Left"
        enabled: area.wayKeys
        onActivated: area.controller.nudgeWay(-1, 0)
    }
    Shortcut {
        sequence: "Right"
        enabled: area.wayKeys
        onActivated: area.controller.nudgeWay(1, 0)
    }
    Shortcut {
        sequence: "Up"
        enabled: area.wayKeys
        onActivated: area.controller.nudgeWay(0, -1)
    }
    Shortcut {
        sequence: "Down"
        enabled: area.wayKeys
        onActivated: area.controller.nudgeWay(0, 1)
    }

    /// A key of a bend of a way (`figurevia:e:1:at0`), not of the grip that makes a new one
    /// (`...:new0`).
    function isBend(key) {
        return /^(figure|camera)via:.*:at\d+$/.test(key)
    }

    // Tooltip text from the controller's data and the catalogue.
    function tipLines(key) {
        if (key === "") {
            return []
        }
        const d = JSON.parse(controller.describe(key))
        // A grip's one line (LH-102): the bridge names the text.
        return d.kind === "grip" ? [area.texts.t(d.tip)] : area.dataLines(d)
    }

    // A mark's lines: its number and time, and where the figure appears or leaves (LH-26).
    function markLines(d) {
        const t = area.texts
        return [t.t("tip.mark", { name: d.name, index: d.index }), t.t("tip.at", { time: t.num(d.time, 1) })]
            .concat(d.arrival === "appear" ? [t.t("tip.arrival")] : [])
            .concat(d.departure === "leave" ? [t.t("tip.departure")] : [])
    }

    // The lines of a tooltip from the described data.
    function dataLines(d) {
        const t = area.texts
        // A note and an image have one line of text each.
        if ({ note: 1, image: 1 }[d.kind]) {
            return [t.t("tip." + d.kind, { text: d.text, file: d.file })]
        }
        switch (d.kind) {
        case "camera":
            return [t.t("tip.camera", { label: d.label }), t.t("tip.lens", { lens: t.num(d.lens, 1), fov: t.num(d.fov, 1) }),
                    t.t("tip.height", { height: t.num(d.height, 2) }), d.shots ? t.t("tip.shots", { shots: d.shots }) : ""]
                .concat(d.rig ? [t.t("tip.rig", { rig: t.t("rig." + d.rig) })] : [])
                .concat(d.follows ? [t.t("tip.follows", { name: d.follows })] : [])
        case "figure":
            return [t.t("tip.figure", { name: d.name })]
        case "mark":
            return area.markLines(d)
        case "bend":
            return [t.t("tip.bend", { index: d.index })]
        case "light":
            // Bounce and flag make no light of their own: no power, no colour.
            return d.gives_light
                ? [t.t("tip.light", { label: d.label, type: t.t("lightKind." + d.type), temp: t.num(d.temp, 0), power: t.num(d.power, 0), beam: t.num(d.beam, 0) })]
                : [t.t("tip.lightPassive", { label: d.label, type: t.t("lightKind." + d.type), beam: t.num(d.beam, 0) })]
        case "object":
            return [t.t("tip.object", { label: d.label }),
                    d.height !== null ? t.t("tip.objectHeight", { height: t.num(d.height, 2) }) : ""]
        case "opening":
            return [t.t("tip.opening", { type: t.t("openingKind." + d.type), width: t.num(d.width, 2) })]
        }
        return []
    }

    QQC2.ToolTip {
        readonly property var lines: area.tipLines(area.tipKey).filter(l => l !== "")
        parent: area
        x: area.tipAt.x + Kirigami.Units.largeSpacing
        y: area.tipAt.y + Kirigami.Units.largeSpacing
        visible: lines.length > 0
        text: lines.join("\n")
    }
}
