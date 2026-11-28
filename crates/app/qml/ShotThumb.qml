import QtQuick
import Kante

// The picture of a shot in a row of the table (D-49): its storyboard picture (LH-74), else the
// view of its camera at the start of the shot, as the tile shows it (LH-36), here small. The
// view is made once the item has a size, and again after an edit, an undo or a change of theme.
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
    /// False for a cell of another column: the view is not made.
    property bool shown: true
    // The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    readonly property bool canPaint: controller !== null && typeof controller.shotImage === "function"
    readonly property bool wantsView: shown && canPaint && source == ""
    // The picture's own size: as high as the cell, as wide as its frame, but not wider.
    readonly property real frameWidth: Math.min(width, height * aspect)

    function paint() {
        if (!wantsView || frameWidth <= 0 || surface.item === null) {
            return
        }

        const px = Math.max(1, Math.round(frameWidth * Screen.devicePixelRatio))
        surface.item.show(controller.shotImage(shotId, px, paletteJson))
    }

    onFrameWidthChanged: paint()
    onPaletteJsonChanged: paint()
    onWantsViewChanged: paint()

    Connections {
        target: thumb.canPaint ? thumb.controller : null
        function onEditRevisionChanged() {
            thumb.paint()
        }
    }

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
        onLoaded: thumb.paint()
    }
}
