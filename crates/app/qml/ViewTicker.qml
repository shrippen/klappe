import QtQuick

// The one tick that makes the camera views of the shot area's pictures (the tiles' and the
// table's) one at a time (NF-05). A view costs a few milliseconds (`make perf`), so ten pictures
// must not stall one frame: a tick makes the view of the registered picture (`ViewPicture`) that
// is on screen, out of date and was painted longest ago, and the next tick follows while another
// is out of date. A picture depends on the plan (an edit, undo or redo, another plan), its width
// and the theme, not on the selection or the playhead, so only a change of those makes it out of
// date. Not `projectJson`: that is the overview, it holds no plan.
//
// `controller` has `shotImage(id, widthPx, paletteJson)` and `editRevision`; without them
// nothing is painted. `shown` is false while the owner is hidden: then nothing is made.
Item {
    id: ticker

    property var controller: null
    property bool shown: true

    readonly property bool canPaint: controller !== null && typeof controller.shotImage === "function"
    readonly property string paletteJson: colors.json
    readonly property real pixelRatio: Screen.devicePixelRatio
    readonly property int interval: 120
    // Counts the changes; a picture is out of date when it shows an earlier round.
    property int round: 0
    // Counts the views made, to tell which picture was painted longest ago.
    property int made: 0
    property var pictures: []

    function register(picture) {
        pictures = pictures.concat([picture])
    }

    function unregister(picture) {
        pictures = pictures.filter(p => p !== picture)
    }

    // A change repaints what is on screen with the next tick, however many changes come before.
    function kick() {
        if (!pause.running) {
            pause.start()
        }
    }

    function refresh() {
        round++
        kick()
    }

    function step() {
        if (!canPaint || !shown) {
            return
        }
        let next = null
        let stale = 0
        for (const picture of pictures) {
            if (!picture.stale) {
                continue
            }
            stale++
            if (next === null || picture.paintedAt < next.paintedAt) {
                next = picture
            }
        }
        if (next !== null) {
            next.paint()
        }
        if (stale > 1) {
            pause.restart()
        }
    }

    onPaletteJsonChanged: refresh()
    onShownChanged: kick()

    Timer {
        id: pause
        interval: ticker.interval
        onTriggered: ticker.step()
    }

    ViewPalette { id: colors }

    Connections {
        target: ticker.canPaint ? ticker.controller : null
        function onEditRevisionChanged() {
            ticker.refresh()
        }
    }
}
