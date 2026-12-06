import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "LayerData.js" as LayerData
import "TrackData.js" as TrackData

// Timeline (round 2, design 1 and 5, D-06): cut order, then figures, set objects with a way
// (LH-24), cameras and lights, each with its own visibility switch (an object's hides its way
// and marks, the object stays with the set); above it the transport bar (LH-60). The layers
// are in LayerPopover on the plan.
//
// Playing: a timer asks the controller to advance by the real time since its last tick; the
// controller (services) does the arithmetic and says when the end is reached.
//
// Dialogue (LH-64): with the switch on, SpeechPlayer has the voice read the scene's dialogue
// while it plays. The switch is off (with the reason in its text) where the system has no voice.
//
// Dragging (LH-61, in KanteTrackTimeline): a mark of a figure, object or camera moves its
// arrival, an edge of a shot in the cut row moves that edge. While the button is down a line
// and the time show where it lands; the controller (services) snaps it to 0.1 s (Shift: free)
// and keeps it between its neighbours; on release one undo step is made. A locked layer is not
// grabbed.
//
// Keys (LH-61, NF-06): a click on a mark, or Enter on the mark under the playhead, picks it
// (a figure's mark is also selected in the plan); Left / Right then move it by 0.1 s, with
// Shift by 1 s, one undo step each, kept between its neighbours as a drag. Escape, a click
// beside the marks or another selection in the plan drop the pick.
Item {
    id: line

    required property var texts
    required property var controller
    /// The speech voice (`available`, `say`, `stop`), null for none.
    property var voice: null
    /// Dialogue is read while playing; the window keeps the choice.
    property bool speak: false
    signal speakToggled(bool on)
    /// All tracks are shown (D-45); off: the cut order and the track of the selected element. The
    /// window keeps the choice.
    property bool allTracks: false
    signal allTracksToggled(bool on)

    readonly property var everySource: TrackData.of(controller.tracksJson)
    // The rows on view; the lanes' indexes point into this. The session says which track holds the
    // selected element.
    readonly property var source: allTracks ? everySource : everySource.filter(tr => tr.kind === "cut" || tr.selected)

    readonly property var speedSteps: [0.25, 0.5, 1]
    readonly property int tickMs: 40
    readonly property real msPerS: 1000
    /// Within this of the end (s), play starts again from the beginning.
    readonly property real endEpsS: 0.05

    readonly property var locks: LayerData.locks(controller.locksJson)

    property bool playing: false
    /// The mark the arrows move: { kind, id, index } of a figure, object or camera track; null
    /// for none.
    property var picked: null
    readonly property real stepS: 0.1
    readonly property real bigStepS: 1
    property bool looping: false
    property real speed: 1

    // "mm:ss,d" with the language's decimal separator, cut off like a timecode (59.96 → 00:59,9).
    readonly property int tenthsPerS: 10
    readonly property int tenthsPerMin: 600
    function clock(s) {
        const tenths = Math.floor(Math.max(0, s) * tenthsPerS + 1e-6)
        const sec = (tenths % tenthsPerMin) / tenthsPerS
        const min = Math.floor(tenths / tenthsPerMin)
        return (min < 10 ? "0" : "") + min + ":" + (sec < 10 ? "0" : "") + texts.fixed(sec, 1)
    }

    function togglePlay() {
        if (playing) {
            playing = false
            return
        }
        if (!looping && controller.time >= controller.duration - endEpsS) {
            controller.seek(0)
        }
        playing = true
    }

    // Locked (backup question), another project, scene or plan: stop, nobody pressed play there.
    onEnabledChanged: {
        if (!enabled) {
            playing = false
        }
    }
    Connections {
        target: line.controller
        function onSwitched() {
            line.playing = false
            line.picked = null
            reader.stop()
        }
        function onSelectedKeyChanged() {
            line.picked = null
        }
    }
    // Also the voice of a scene that has ended by itself.
    onSpeakChanged: {
        if (!speak) {
            reader.stop()
        }
    }

    SpeechPlayer {
        id: reader
        controller: line.controller
        voice: line.voice
        active: line.playing && line.speak && line.voice !== null && line.voice.available
    }

    Timer {
        id: clock
        interval: line.tickMs
        repeat: true
        running: line.playing
        property double lastMs: 0
        onRunningChanged: lastMs = Date.now()
        onTriggered: {
            const now = Date.now()
            const dt = (now - lastMs) / line.msPerS
            lastMs = now
            const more = line.controller.advance(dt, line.speed, line.looping ? "shot" : "off")
            if (!more) {
                // The end of the scene: what is being said is read to its end.
                reader.letFinish = true
                line.playing = false
            }
        }
    }

    // Moves what a drag holds: the time it lands on while the button is down, the move itself on
    // release (the controller says it again, snapped).
    function drag(key, seconds, done, shift) {
        if (done) {
            controller.dropTime(key, lanes.dragSeconds, "free")
            return
        }
        lanes.dragSeconds = controller.dragTime(key, seconds, shift ? "free" : "tenths")
    }

    // Picks mark `marker` of row `index` (-1: none). A figure's mark is selected in the plan
    // first: that selection drops an older pick.
    function pick(index, marker) {
        const tr = index >= 0 ? source[index] : null
        if (!tr || marker < 0) {
            picked = null
            return
        }
        if (tr.kind === "figure") {
            controller.showLink("mark", tr.id, marker)
        }
        picked = { kind: tr.kind, id: tr.id, index: marker }
    }

    function isPicked(tr, marker) {
        return picked !== null && picked.kind === tr.kind && picked.id === tr.id && picked.index === marker
    }

    // The cut order's lanes are named by their number, so each eye button and row says which one
    // it is.
    function cutLaneName(lane) {
        return lane === 1 ? texts.t("timeline.cut") : texts.t("timeline.cut") + " " + lane
    }

    // The services' tracks in KanteTrackTimeline's shape.
    readonly property var tracks: source.map(tr => ({
        name: tr.kind === "cut" ? line.cutLaneName(tr.lane) : tr.name,
        label: tr.label,
        shown: tr.shown,
        locked: line.locks[tr.layer] === true,
        // Only the edges of a shot are dragged, not the walks between marks or a light's span.
        segments: tr.segments.map(s => ({ from: s.from_s, to: s.to_s, text: s.text, selected: s.selected,
                                          locked: tr.kind !== "cut" })),
        markers: tr.markers.map((m, i) => ({ at: m.at_s, text: m.text, selected: line.isPicked(tr, i) }))
    }))

    // The height is the window's (D-71, Workspace): the track list scrolls inside, the transport bar
    // stays. Folded, only the bar shows.
    property bool folded: false
    /// The bar alone, and the bar with the ruler and one row: the least a lowered divider may leave.
    readonly property real headHeight: head.implicitHeight + 2 * Kirigami.Units.smallSpacing
    readonly property real rowsMin: headHeight + lanes.rulerHeight + lanes.trackHeight

    ColumnLayout {
        id: column
        anchors.fill: parent
        anchors.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        RowLayout {
            id: head
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            KanteTransportBar {
                id: bar
                objectName: "transport"
                Layout.fillWidth: true
                metronomeVisible: false
                countInVisible: false
                markersVisible: true
                timeFormat: "mm:ss,d"
                positionText: line.clock(line.controller.time) + " / " + line.clock(line.controller.duration)
                speedSteps: line.speedSteps
                playing: line.playing
                looping: line.looping
                speed: line.speed
                position: line.controller.time
                duration: line.controller.duration
                rewindText: line.texts.t("timeline.start")
                playText: line.texts.t("timeline.play")
                pauseText: line.texts.t("timeline.pause")
                loopText: line.texts.t("timeline.loop")
                speedText: line.texts.t("timeline.speed")
                markerBackText: line.texts.t("timeline.markerBack")
                markerOnText: line.texts.t("timeline.markerOn")
                positionName: line.texts.t("timeline.position")
                accessibleName: line.texts.t("timeline.transport")

                onRewind: line.controller.seek(0)
                onPlayToggled: line.togglePlay()
                onLoopToggled: line.looping = !line.looping
                onSpeedChangeRequested: s => line.speed = s
                onMarkerStepRequested: direction => line.controller.stepMark(direction)
            }

            KanteSwitch {
                objectName: "allTracksSwitch"
                text: line.texts.t("timeline.allTracks")
                checked: line.allTracks
                onToggled: {
                    line.allTracksToggled(checked)
                    // The window's answer, not this click, says what is on.
                    checked = Qt.binding(() => line.allTracks)
                }
            }

            KanteSwitch {
                objectName: "speakSwitch"
                readonly property bool usable: line.voice !== null && line.voice.available
                text: usable ? line.texts.t("timeline.speak") : line.texts.t("timeline.speakNone")
                enabled: usable
                checked: usable && line.speak
                onToggled: {
                    line.speakToggled(checked)
                    // The window's answer, not this click, says what is on.
                    checked = Qt.binding(() => usable && line.speak)
                }
            }
        }

        KanteScrollArea {
            id: scroll
            objectName: "tracksScroll"
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: !line.folded

            KanteTrackTimeline {
                id: lanes
                objectName: "tracks"
                width: parent.width
                height: implicitHeight
                duration: Math.max(1, line.controller.duration)
                position: line.controller.time
                tracks: line.tracks
                hideText: line.texts.t("timeline.hide")
                showText: line.texts.t("timeline.show")
                accessibleName: line.texts.t("toggle.timeline")
                draggable: true
                formatTime: seconds => line.clock(seconds)

                onSeek: seconds => line.controller.seek(seconds)
                onToggleShown: index => {
                    const tr = line.source[index]
                    line.controller.setTrack(tr.id, tr.shown ? "hidden" : "shown")
                }
                onSegmentClicked: (index, segment) => {
                    const tr = line.source[index]
                    if (tr.kind === "cut") {
                        line.controller.selectShot(tr.segments[segment].key)
                    }
                }

                onMarkDragged: (index, marker, seconds, done, shift) => {
                    const tr = line.source[index]
                    line.drag(tr.kind + ":" + marker + ":" + tr.id, seconds, done, shift)
                }
                onEdgeDragged: (index, segment, edge, seconds, done, shift) => {
                    const tr = line.source[index]
                    line.drag("shot-" + edge + ":0:" + tr.segments[segment].key, seconds, done, shift)
                }
                onMarkerPicked: (index, marker) => line.pick(index, marker)
                onMarkerStepped: (index, marker, direction, shift) => {
                    const tr = line.source[index]
                    line.controller.nudgeTime(tr.kind + ":" + marker + ":" + tr.id,
                                              direction * (shift ? line.bigStepS : line.stepS))
                }
            }
        }
    }
}
