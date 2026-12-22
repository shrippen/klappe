pragma ComponentBehavior: Bound
import QtQuick
import org.kde.kirigami as Kirigami
import Kante

// What each camera sees, as a small picture beside its body in the plan (LH-113, LH-36), on the
// side it does not look at, with a frame in the camera's colour, a header "A · 14.1" (camera, its
// shot now) and a short line to the body (D-59); the picture lies clear of the body and its label
// and stays in the visible area. Only
// the cameras whose body is on screen get one (`controller.cameraSpots()` lists those the layer
// and the track filter leave, the canvas those in view), at the small width the picture needs.
// A picture costs a few milliseconds (`make perf`), so a tick of `interval` ms makes one picture,
// the next camera that is out of date, and a change leaves the rest as it was: ten cameras bring
// the plan no lost frame (NF-05). The items stay while the cameras stay; only their place moves.
Item {
    id: thumbs

    required property var texts
    required property var controller
    /// The plan's canvas: where a body stands on screen.
    required property var canvas
    /// What floating columns cover at the left and right edge, in px.
    property real leftInset: 0
    property real rightInset: 0
    /// The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    readonly property real pictureWidth: KanteStyle.unit(64)
    readonly property real headerHeight: KanteStyle.unit(16)
    /// Between the clear space round a body and the corner of its picture; the line runs here.
    readonly property real gap: KanteStyle.unit(14)
    /// Least clear space round a body, and the width of a character of its label.
    readonly property real minReach: KanteStyle.unit(10)
    readonly property real charWidth: KanteStyle.unit(8)
    /// Right of a body its VFX and shot tags stand above and below it: up to `tagRise` times
    /// its clear space from its middle (cameras.rs), and half a tag more.
    readonly property real tagRise: 1.6
    readonly property real tagHalf: KanteStyle.unit(8)
    /// Below this a view counts as straight up or down, not to a side.
    readonly property real straight: 1e-6
    /// Between the camera and its shot.
    readonly property string separator: " \u00b7 "
    readonly property int interval: 120
    readonly property bool canPaint: controller !== null && typeof controller.cameraSpots === "function"
                                     && typeof controller.cameraImageOf === "function"

    readonly property string paletteJson: colors.json
    // The cameras listed, `{ id, x_m, y_m, facing_deg, aspect, label, color, shot, reach_m }` by
    // id; `ids` changes only when a camera comes or goes, so the items below are not made again with every change.
    property var spotById: ({})
    property var ids: []
    // Counts the changes; a picture is out of date when it shows an earlier one.
    property int round: 0
    // Counts the pictures made, to tell which camera was painted longest ago.
    property int made: 0

    ViewPalette { id: colors }

    // Whether a picture goes to the far side of its axis (right, below): as `wanted`, unless
    // only the other side has room for it.
    function farSide(wanted, fitsNear, fitsFar) {
        const fits = wanted ? fitsFar : fitsNear
        const otherFits = wanted ? fitsNear : fitsFar
        return fits || !otherFits ? wanted : !wanted
    }

    function clamp(value, low, high) {
        return Math.max(low, Math.min(value, high))
    }

    // Reads the spots again: where each body stands, and which cameras there are.
    function readSpots() {
        const spots = JSON.parse(controller.cameraSpots())
        const byId = {}
        for (const spot of spots) {
            byId[spot.id] = spot
        }
        spotById = byId
        const next = spots.map(s => s.id)
        if (next.join("\n") !== ids.join("\n")) {
            ids = next
        }
    }

    // One tick: the spots, then the picture of the camera in view that is out of date and was
    // painted longest ago (round robin: while changes keep coming, each camera gets its turn);
    // the next tick follows while another is out of date.
    function step() {
        if (!canPaint || !visible) {
            return
        }
        readSpots()
        let next = null
        let stale = 0
        for (let i = 0; i < items.count; i++) {
            const item = items.itemAt(i)
            if (!item || !item.inView || item.shownRound === round) {
                continue
            }
            stale++
            if (next === null || item.paintedAt < next.paintedAt) {
                next = item
            }
        }
        if (next !== null) {
            next.paint()
        }
        if (stale > 1) {
            pause.start()
        }
    }

    function refresh() {
        round++
        if (!pause.running) {
            pause.start()
        }
    }

    onVisibleChanged: refresh()
    onPaletteJsonChanged: refresh()
    Component.onCompleted: refresh()

    Timer {
        id: pause
        interval: thumbs.interval
        onTriggered: thumbs.step()
    }

    Connections {
        target: thumbs.canPaint ? thumbs.controller : null
        function onSessionRevisionChanged() {
            if (thumbs.visible) {
                thumbs.refresh()
            }
        }
    }

    Repeater {
        id: items
        model: thumbs.ids

        delegate: Item {
            id: thumb
            required property string modelData
            readonly property var spot: thumbs.spotById[modelData]
                                        || { x_m: 0, y_m: 0, facing_deg: 0, aspect: 1.5, label: "", color: "", shot: "", reach_m: 0 }
            readonly property point body: thumbs.canvas.mapFromModel(spot.x_m, spot.y_m)
            // Clear space round the body, its label and its tag: the picture stays outside it.
            readonly property real reach: Math.max(
                thumbs.minReach,
                thumbs.canvas.mapFromModel(spot.x_m + spot.reach_m, spot.y_m).x - body.x,
                spot.label.length * thumbs.charWidth / 2)
            // The picture's side: opposite the view (0° right, clockwise), so it covers none of
            // the view cone's start.
            readonly property real heading: (thumb.spot.facing_deg || 0) * Math.PI / 180
            readonly property real areaRight: thumbs.width - thumbs.rightInset
            // From the body's middle to the picture's nearest corner, along each axis.
            readonly property real dx: thumb.reach + thumbs.gap / 2
            readonly property real dy: thumb.onRight ? thumb.reach * thumbs.tagRise + thumbs.tagHalf + thumbs.gap / 2 : thumb.dx
            readonly property bool onRight: thumbs.farSide(Math.cos(thumb.heading) < -thumbs.straight,
                                                         thumb.body.x - thumb.dx - thumb.width >= thumbs.leftInset,
                                                         thumb.body.x + thumb.dx + thumb.width <= thumb.areaRight)
            readonly property bool isBelow: thumbs.farSide(Math.sin(thumb.heading) < -thumbs.straight,
                                                         thumb.body.y - thumb.dy - thumb.height >= 0,
                                                         thumb.body.y + thumb.dy + thumb.height <= thumbs.height)
            readonly property color frameColor: spot.color ? KanteStyle.labelColor(spot.color) : KanteStyle.frameColor
            readonly property bool inView: thumb.body.x >= thumbs.leftInset && thumb.body.y >= 0
                                           && thumb.body.x <= thumb.areaRight && thumb.body.y <= thumbs.height
            property int shownRound: -1
            property int paintedAt: 0

            objectName: "cameraThumb-" + modelData
            visible: inView
            x: thumbs.clamp(thumb.onRight ? thumb.body.x + thumb.dx : thumb.body.x - thumb.dx - thumb.width, thumbs.leftInset, thumb.areaRight - thumb.width)
            y: thumbs.clamp(thumb.isBelow ? thumb.body.y + thumb.dy : thumb.body.y - thumb.dy - thumb.height, 0, thumbs.height - thumb.height)
            width: thumbs.pictureWidth
            height: thumbs.headerHeight + width / spot.aspect

            // Only a camera in view is painted, and only when it shows an earlier round.
            function paint() {
                if (!inView || surface.item === null) {
                    return
                }
                const px = Math.max(1, Math.round(width * Screen.devicePixelRatio))
                const image = thumbs.controller.cameraImageOf(modelData, px, thumbs.paletteJson)
                surface.item.show(image)
                shownRound = thumbs.round
                paintedAt = ++thumbs.made
            }

            // A camera that comes into view gets its picture with the next tick.
            onInViewChanged: {
                if (inView) {
                    thumbs.refresh()
                }
            }

            Rectangle {
                objectName: "cameraFrame-" + thumb.modelData
                anchors.fill: parent
                color: KanteStyle.backgroundColor
                border.width: KanteStyle.borderWidth
                border.color: thumb.frameColor
            }
            Text {
                objectName: "cameraHeader-" + thumb.modelData
                x: KanteStyle.unit(4)
                width: parent.width - 2 * x
                height: thumbs.headerHeight
                verticalAlignment: Text.AlignVCenter
                elide: Text.ElideRight
                font: KanteStyle.smallFont
                color: KanteStyle.textColor
                text: thumb.spot.shot ? thumb.spot.label + thumbs.separator + thumb.spot.shot : thumb.spot.label
            }
            Loader {
                id: surface
                x: KanteStyle.borderWidth
                y: thumbs.headerHeight
                width: parent.width - 2 * KanteStyle.borderWidth
                height: parent.height - thumbs.headerHeight - KanteStyle.borderWidth
                source: thumbs.surfaceSource
                onLoaded: thumbs.refresh()
            }

            // The short line from the picture's point nearest the body to the body's rim; it
            // hangs off the item (outside its box), so the item is not clipped.
            Rectangle {
                objectName: "cameraLeader-" + thumb.modelData
                readonly property real nearX: thumbs.clamp(thumb.body.x, thumb.x, thumb.x + thumb.width)
                readonly property real nearY: thumbs.clamp(thumb.body.y, thumb.y, thumb.y + thumb.height)
                x: nearX - thumb.x
                y: nearY - thumb.y
                width: Math.max(0, Math.hypot(thumb.body.x - nearX, thumb.body.y - nearY) - thumb.reach)
                height: KanteStyle.borderWidth
                color: thumb.frameColor
                rotation: Math.atan2(thumb.body.y - nearY, thumb.body.x - nearX) * 180 / Math.PI
                transformOrigin: Item.Left
            }
        }
    }
}
