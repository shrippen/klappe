import QtQuick
import Kante

// The picture of a shot in a row of the table (D-49): its storyboard picture (LH-74), else the
// view of its camera at the start of the shot, as the tile shows it (LH-36), here small. The view
// is made by the table's `ViewTicker`, one per tick and only for a row on screen (NF-05).
Item {
    id: thumb

    /// The shot's id, for `shotImage`.
    property string shotId: ""
    /// The storyboard picture as a URL; empty for none.
    property url source: ""
    /// Width to height of the shot's camera frame.
    property real aspect: 1.5
    property var ticker: null
    /// The row is on screen.
    property bool inView: false
    // The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    // The picture's own size: as high as the cell, as wide as its frame, but not wider.
    readonly property real frameWidth: Math.min(width, height * aspect)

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
        active: view.wants
        source: thumb.surfaceSource
        onLoaded: view.reset()
    }

    ViewPicture {
        id: view
        ticker: thumb.ticker
        surface: surface
        shotId: thumb.shotId
        wants: thumb.ticker.canPaint && thumb.source == ""
        inView: thumb.inView
        width: thumb.frameWidth
    }
}
