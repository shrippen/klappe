import QtQuick

// One picture of a `ViewTicker`: the camera view of shot `shotId` in `surface`, a Loader of the
// element that shows an image (`show(image)`). It is out of date until the ticker's round and its
// width in device pixels are those it was made for; the ticker asks `paint()` when it is its turn.
QtObject {
    id: picture

    required property var ticker
    required property var surface
    property string shotId: ""
    /// The view is wanted at all (no storyboard picture takes its place).
    property bool wants: false
    /// The picture is on screen.
    property bool inView: false
    /// The width the view is made at, in device independent pixels.
    property real width: 0

    readonly property int px: Math.max(1, Math.round(width * ticker.pixelRatio))
    property int shownRound: -1
    property int shownPx: 0
    property int paintedAt: 0
    readonly property bool stale: wants && inView && width > 0 && surface.item !== null
                                  && (shownRound !== ticker.round || shownPx !== px)

    function paint() {
        if (!stale) {
            return
        }

        surface.item.show(ticker.controller.shotImage(shotId, px, ticker.paletteJson))
        shownRound = ticker.round
        shownPx = px
        paintedAt = ++ticker.made
    }

    // A new surface is empty, whatever it showed before.
    function reset() {
        shownRound = -1
    }

    // A picture that comes into view, grows or shows the view again gets it with the next tick.
    onStaleChanged: if (stale) { ticker.kick() }
    Component.onCompleted: ticker.register(picture)
    Component.onDestruction: ticker.unregister(picture)
}
