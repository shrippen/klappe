import QtQuick
import Kante

// The picture of a shot in a row of the table (D-49): its storyboard picture (LH-74), else the
// view of its camera at the start of the shot, as the tile shows it (LH-36), here small. The
// view is not made here but when the table's tick asks (`scheduler`, `ShotTable`): one view per
// tick, only for a row on screen (NF-05, as `ShotTiles`).
Item {
    id: thumb

    /// The shot's id, for `shotImage(id, widthPx, paletteJson)`.
    property string shotId: ""
    /// The storyboard picture as a URL; empty for none.
    property url source: ""
    /// Width to height of the shot's camera frame.
    property real aspect: 1.5
    // The controller, as in the tiles: without `shotImage` the stage stays empty.
    property var controller: null
    property string paletteJson: ""
    /// The table: `round` (counts the changes), `made`, `register`, `unregister`, `kick`.
    property var scheduler: null
    /// The row is on screen.
    property bool inView: false
    // The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    readonly property bool canPaint: controller !== null && typeof controller.shotImage === "function"
    readonly property bool wantsView: canPaint && source == ""
    // The picture's own size: as high as the cell, as wide as its frame, but not wider.
    readonly property real frameWidth: Math.min(width, height * aspect)
    readonly property int px: Math.max(1, Math.round(frameWidth * Screen.devicePixelRatio))

    property int shownRound: -1
    property int shownPx: 0
    property int paintedAt: 0
    readonly property bool stale: wantsView && inView && frameWidth > 0 && surface.item !== null
                                  && scheduler !== null && (shownRound !== scheduler.round || shownPx !== px)

    function paint() {
        if (!stale) {
            return
        }

        surface.item.show(controller.shotImage(shotId, px, paletteJson))
        shownRound = scheduler.round
        shownPx = px
        paintedAt = ++scheduler.made
    }

    // A row that comes into view, grows or needs the view again gets it with the next tick.
    onStaleChanged: if (stale && scheduler) { scheduler.kick() }
    Component.onCompleted: if (scheduler) { scheduler.register(thumb) }
    Component.onDestruction: if (scheduler) { scheduler.unregister(thumb) }

    Image {
        objectName: "shotThumbImage"
        anchors.fill: parent
        visible: thumb.source != ""
        source: thumb.source
        fillMode: Image.PreserveAspectFit
        horizontalAlignment: Image.AlignLeft
        sourceSize.height: thumb.height
    }

    Loader {
        id: surface
        objectName: "shotThumbView"
        anchors.verticalCenter: parent.verticalCenter
        width: thumb.frameWidth
        height: thumb.frameWidth / thumb.aspect
        active: thumb.wantsView
        source: thumb.surfaceSource
        // A new surface is empty, whatever it showed before.
        onLoaded: thumb.shownRound = -1
    }
}
