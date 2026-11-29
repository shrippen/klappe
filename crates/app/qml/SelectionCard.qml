import QtQuick
import QtQuick.Controls as QQC2
import Kante
import "SelectionData.js" as SelectionData

// The card of the selection (D-04, D-46): the fields of the object, the door or window, the wall,
// the camera, the lamp, the drawing, the image and the mark in one card beside the selected
// element, with a pointer at it. Its head names the element. A camera shows two sections
// (camera, mark at the playhead). A value applies on Enter or when its field loses the keyboard;
// Escape closes the card. It follows the element when the plan is panned, zoomed
// or played, stays inside the plan (on the left of the element when the right has no room) and
// keeps clear of the mouse pointer: it does not open under it. Nothing is selected, or several
// things, or the 3D view shows: no card.
KantePopover {
    id: card

    required property var texts
    required property var controller
    /// The plan's KanteShapeCanvas: the element's place, in its pixels.
    required property Item canvas
    /// The mouse pointer in the canvas's pixels, when it is over it.
    property point pointer: Qt.point(0, 0)
    property bool pointerOver: false
    /// The 3D view shows: the plan's shape is not on view, so there is no card (D-46).
    property bool free: false

    readonly property string key: controller.selectedKey
    /// What the bridge says of the selected element, asked once for all sections.
    readonly property var described: SelectionData.describe(card.controller)
    /// A change of tool closes the card, the selection stays (a typed measure uses it): a new
    /// selection, or a click on the element, opens the card again.
    property bool dismissed: false
    readonly property bool wanted: !card.dismissed && !card.free && !!card.head
    /// The rest of the fields of every section.
    property bool expanded: false
    /// A field has the focus: letters and Delete are text, not keys for the selection.
    readonly property bool typing: card.sections.some(s => s.typing)
    readonly property var sections: [objectSection, openingSection, wallSection, cameraSection,
        lightSection, drawingSection, imageSection, markSection]
    /// The head: what the first section that shows calls the element.
    readonly property string head: (card.sections.find(s => s.shown) || { title: "" }).title

    // The plan keeps the keyboard (zoom keys, Escape for a drag); a field takes it on a click.
    // The card goes with the selection, not with a click or a key.
    // The head names the element.
    title: card.head
    focus: false
    closeOnOutside: false
    closePolicy: QQC2.Popup.NoAutoClose

    // Escape in a field of the card drops what was typed there, closes the card and gives the
    // keyboard back to the plan; the next Escape clears the selection (PlanArea).
    Shortcut {
        sequence: "Escape"
        enabled: card.typing
        onActivated: {
            card.discardTyped()
            card.dismissed = true
            card.canvas.forceActiveFocus()
        }
    }

    // The field with the keyboard, if a LabeledField, forgets its typed text.
    function discardTyped() {
        let item = card.canvas.Window.window ? card.canvas.Window.window.activeFocusItem : null
        while (item && item.discard === undefined) {
            item = item.parent
        }
        if (item) {
            item.discard()
        }
    }

    // Another element: a field still typed in loses the keyboard, which applies nothing (the
    // selection changed); the fields then show the new element.
    function follow() {
        if (card.typing) {
            card.canvas.forceActiveFocus()
        }
        Qt.callLater(() => card.sections.forEach(s => s.fill && s.fill()))
    }

    onKeyChanged: {
        card.follow()
        card.dismissed = false
        card.place()
    }
    onFreeChanged: place()
    onWantedChanged: place()
    onImplicitWidthChanged: place()
    onImplicitHeightChanged: place()

    Connections {
        target: card.canvas
        function onPanXChanged() { card.place() }
        function onPanYChanged() { card.place() }
        function onZoomChanged() { card.place() }
        function onShapesChanged() { card.place() }
        function onWidthChanged() { card.place() }
        function onHeightChanged() { card.place() }
        function onVisibleChanged() { card.place() }
    }

    // "Add heights" (LH-93): the card shows the object's height field and gives it the keyboard.
    function focusHeight() {
        card.expanded = true
        card.dismissed = false
        // The card opens with the new selection; its fields are laid out a moment later.
        Qt.callLater(objectSection.focusHeight)
    }

    // The shape that stands for the element: the last of its key with a caption (the body of
    // a camera or a figure, not its path or view cone), else the last of its key.
    function shapeOf(shapes) {
        let last = null
        let captioned = null
        for (const s of shapes) {
            if (s.key !== card.key) {
                continue
            }
            last = s
            if (s.text !== "") {
                captioned = s
            }
        }
        return captioned || last
    }

    // Its box in the canvas's pixels, kept inside the canvas.
    function boxOf(shape) {
        const c = card.canvas
        let left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity
        const grow = shape.kind === "circle" ? shape.radius : 0
        for (let i = 0; i + 1 < shape.points.length; i += 2) {
            const p = c.mapFromModel(shape.points[i], shape.points[i + 1])
            left = Math.min(left, p.x - grow * c.zoom)
            right = Math.max(right, p.x + grow * c.zoom)
            top = Math.min(top, p.y - grow * c.zoom)
            bottom = Math.max(bottom, p.y + grow * c.zoom)
        }
        const keep = (v, max) => Math.max(0, Math.min(v, max))
        return { left: keep(left, c.width), right: keep(right, c.width),
                 mid: keep((top + bottom) / 2, c.height) }
    }

    // A lamp's box with its beam: the card opens beside both, so it never covers the cone
    // (Q3-08). Other elements keep their own box.
    function reachOf(box, shapes) {
        if (card.key.indexOf("light:") !== 0) {
            return box
        }
        let left = box.left, right = box.right
        for (const s of shapes) {
            if (s.key === card.key && s.text === "") {
                const b = card.boxOf(s)
                left = Math.min(left, b.left)
                right = Math.max(right, b.right)
            }
        }
        return { left: left, right: right, mid: box.mid }
    }

    // Reaches differing by less than this many pixels count as equal.
    readonly property real leanSlack: 2

    // The side away from the beam: the opposite of where `reach` extends further than `body`;
    // null when it extends as far both ways (a beam up or down) or not at all.
    function leanOf(body, reach) {
        const toRight = reach.right - body.right
        const toLeft = body.left - reach.left
        if (Math.abs(toRight - toLeft) < card.leanSlack) {
            return null
        }
        return toRight > toLeft ? KantePopover.Side.Left : KantePopover.Side.Right
    }

    // The element's box as the rectangle the card opens beside, its height only the middle.
    function rectOf(box) {
        return Qt.rect(box.left, box.mid, box.right - box.left, 0)
    }

    // Where the card would stand on `side` of the box, in canvas pixels, inside the canvas.
    function slot(box, side) {
        return card.rectSlot(card.canvas, card.rectOf(box), card.canvas, side)
    }

    function holds(s) {
        const p = card.pointer
        return card.pointerOver && p.x >= s.x && p.x <= s.x + card.implicitWidth
            && p.y >= s.y && p.y <= s.y + card.implicitHeight
    }

    // The mouse pointer is over the slot, which the card would cover; one the user is already
    // over (the card itself) does not count, or the card would run from the hand.
    function covers(s) {
        return card.holds(s) && !over.hovered
    }

    // The side of the element for the card: the one away from its beam (`lean`), else the one it has, else right; then the other one;
    // a side where it fits and does not cover the pointer first. No room on either side: Auto,
    // the card covers the element inside the plan.
    function sideFor(box, lean) {
        const right = KantePopover.Side.Right
        const left = KantePopover.Side.Left
        const kept = lean || (card.visible && card.pointerSide === "right" ? left : right)
        const sides = [kept, kept === right ? left : right]
        const fits = side => card.slot(box, side).fits
        const free = sides.find(side => fits(side) && !card.covers(card.slot(box, side)))
        return free || sides.find(fits) || KantePopover.Side.Auto
    }

    // Placing lays the card out, which changes its size and asks to place it again: that
    // asks wait for the run in progress, which then goes over with the new size.
    readonly property int maxRuns: 4
    property bool placing: false
    property bool placeAgain: false

    function place() {
        if (card.placing) {
            card.placeAgain = true
            return
        }
        card.placing = true
        for (let run = 0; run < card.maxRuns; run++) {
            card.placeAgain = false
            card.placeOnce()
            if (!card.placeAgain) {
                break
            }
        }
        card.placing = false
    }

    function placeOnce() {
        // A hidden plan (another tab of the narrow step) takes the card with it: a popup would
        // stay in the overlay.
        if (!card.wanted || card.canvas.width <= 0 || !card.canvas.visible) {
            card.close()
            return
        }
        const shape = card.shapeOf(card.canvas.shapes)
        if (!shape) {
            card.close()
            return
        }
        const body = card.boxOf(shape)
        const box = card.reachOf(body, card.canvas.shapes)
        card.openAtRect(card.canvas, card.rectOf(box), card.canvas, card.sideFor(box, card.leanOf(body, box)))
    }

    HoverHandler { id: over }

    ObjectCard {
        id: objectSection
        expanded: card.expanded
        showMore: false
        objectName: "objectCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    OpeningCard {
        id: openingSection
        objectName: "openingCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    WallCard {
        id: wallSection
        objectName: "wallCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    CameraCard {
        id: cameraSection
        expanded: card.expanded
        showMore: false
        objectName: "cameraCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    LightCard {
        id: lightSection
        objectName: "lightCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    DrawingCard {
        id: drawingSection
        objectName: "drawingCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    ImageCard {
        id: imageSection
        objectName: "imageCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }
    MarkCard {
        id: markSection
        showLabel: cameraSection.shown || objectSection.shown
        expanded: card.expanded
        showMore: false
        objectName: "markCard"
        texts: card.texts
        controller: card.controller
        described: card.described
    }

    KanteButton {
        objectName: "cardMore"
        visible: objectSection.shown || cameraSection.shown || markSection.shown
        emphasis: KanteButton.Emphasis.Quiet
        size: KanteButton.Size.Small
        text: card.texts.t(card.expanded ? "card.less" : "card.more")
        onClicked: card.expanded = !card.expanded
    }
}
