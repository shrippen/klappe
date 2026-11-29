import QtQuick
import org.kde.kirigami as Kirigami
import Kante

// What each camera sees, as a small picture above and right of its body in the plan (LH-113,
// LH-36), with a frame in the camera's colour, a header "A · 14.1" (camera, its shot now) and a
// short line to the body (D-59); the picture lies clear of the body and its label. Only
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
    /// The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    readonly property real pictureWidth: KanteStyle.unit(64)
    readonly property real headerHeight: KanteStyle.unit(16)
    /// Between the clear space round a body and the corner of its picture; the line runs here.
    readonly property real gap: KanteStyle.unit(14)
    /// Radius of a body with its nose, in metres (`BODY_RADIUS_M + NOSE_M` of the display list).
    readonly property real bodyReachM: 0.5
    /// Least clear space round a body, and the width of a character of its label.
    readonly property real minReach: KanteStyle.unit(10)
    readonly property real charWidth: KanteStyle.unit(8)
    /// Between the camera and its shot.
    readonly property string separator: " \u00b7 "
    readonly property int interval: 120
    readonly property bool canPaint: controller !== null && typeof controller.cameraSpots === "function"
                                     && typeof controller.cameraImageOf === "function"

    readonly property string paletteJson: colors.json
    // The cameras listed, `{ id, x_m, y_m, aspect, label, color, shot }` by id; `ids` changes only when a camera
    // comes or goes, so the items below are not made again with every change.
    property var spotById: ({})
    property var ids: []
    // Counts the changes; a picture is out of date when it shows an earlier one.
    property int round: 0
    // Counts the pictures made, to tell which camera was painted longest ago.
    property int made: 0

    ViewPalette { id: colors }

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
                                        || { x_m: 0, y_m: 0, aspect: 1.5, label: "", color: "", shot: "" }
            readonly property point body: thumbs.canvas.mapFromModel(spot.x_m, spot.y_m)
            // Clear space round the body, its label and its tag: the picture stays outside it.
            readonly property real reach: Math.max(
                thumbs.minReach,
                thumbs.canvas.mapFromModel(spot.x_m + thumbs.bodyReachM, spot.y_m).x - body.x,
                spot.label.length * thumbs.charWidth / 2)
            // The picture's lower left corner lies this far up and right of the body.
            readonly property real corner: reach + thumbs.gap / 2
            readonly property real edge: reach * Math.SQRT1_2
            readonly property color frameColor: spot.color ? KanteStyle.labelColor(spot.color) : KanteStyle.frameColor
            readonly property bool inView: body.x >= 0 && body.y >= 0
                                           && body.x <= thumbs.width && body.y <= thumbs.height
            property int shownRound: -1
            property int paintedAt: 0

            objectName: "cameraThumb-" + modelData
            visible: inView
            x: body.x + corner
            y: body.y - corner - height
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

            // The short line from the body's edge to the picture's corner; it hangs off the item
            // (outside its box), so the item is not clipped.
            Rectangle {
                objectName: "cameraLeader-" + thumb.modelData
                x: -(thumb.corner - thumb.edge)
                y: thumb.height + (thumb.corner - thumb.edge)
                width: (thumb.corner - thumb.edge) * Math.SQRT2
                height: KanteStyle.borderWidth
                color: thumb.frameColor
                rotation: -45
                transformOrigin: Item.Left
            }
        }
    }
}
