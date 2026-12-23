import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// K-76: the figures over the running time. A row per figure, the book from left to right by the
// length of its scenes; a full block is a scene with a reply, a low bar one without. Each row is
// one drawing, so 300 scenes and 60 figures stay a few dozen items.
//
//            1      2          3    4          Szenen   Längste Pause   <- numbers thinned out
//  ANNA      ██████            ████            2        1 3/8
//  BOB       ▁▁▁▁▁▁ ██████████                 2        –
//  BOB · Szene 2 · INT. SAAL · 1 3/8 Seiten · mit Rede                <- the chosen block
//
// The pointer shows a block's scene in a tip; a click opens it (`sceneRequested`). With the
// keyboard: up and down choose the row, left and right its blocks, Home and End the first and
// last, Enter opens the scene, Esc lets go.
ColumnLayout {
    id: chart

    required property var texts
    /// `{ scenes: [{ id, number, heading, eighths, length }], rows: [{ id, name, pause,
    /// marks: [{ scene, speaks }] }] }`, as `controller.figureCourse` has it.
    property var course: ({ scenes: [], rows: [] })
    /// The rows keep the figures with this text in their name.
    property string filter: ""
    /// The block chosen, as ids of figure and scene, so it stays over a new calculation and a new
    /// order; empty for none.
    property string figure: ""
    property string scene: ""
    signal sceneRequested(string id)

    readonly property var scenes: course.scenes || []
    readonly property string needle: filter.trim().toLowerCase()
    readonly property var rows: (course.rows || []).filter(r => needle === "" || r.name.toLowerCase().includes(needle))
    /// The eighths before each scene, and all of them at the end; a scene without a length
    /// counts as one eighth, so it can be seen.
    readonly property var starts: scenes.reduce((sum, s) => {
        sum.push(sum[sum.length - 1] + Math.max(1, s.eighths))
        return sum
    }, [0])
    readonly property real total: Math.max(1, starts[starts.length - 1])

    readonly property real nameWidth: Math.min(Kirigami.Units.gridUnit * 9, width * 0.22)
    readonly property real countWidth: Kirigami.Units.gridUnit * 3.5
    readonly property real pauseWidth: Kirigami.Units.gridUnit * 5
    readonly property real gap: Kirigami.Units.smallSpacing
    readonly property real chartWidth: Math.max(1, width - nameWidth - countWidth - pauseWidth - 3 * gap - scrollWidth)
    readonly property real scrollWidth: Kirigami.Units.gridUnit
    readonly property real rowHeight: Kirigami.Units.gridUnit * 1.6
    readonly property real speechHeight: Kirigami.Units.gridUnit
    readonly property real silentHeight: Math.max(2, KanteStyle.unit(3))
    /// How far beside a block the pointer still finds it.
    readonly property real reach: KanteStyle.unit(3)

    spacing: Kirigami.Units.smallSpacing

    function xOf(index) {
        return starts[index] / total * chartWidth
    }

    // The mark of `row` at `x`, or the nearest within reach; -1 for none. Example: in a book of
    // 300 scenes a block is a pixel or two wide.
    function markAt(row, x) {
        let best = -1
        let distance = reach
        for (let i = 0; i < row.marks.length; i++) {
            const left = xOf(row.marks[i].scene)
            const right = xOf(row.marks[i].scene + 1)
            const off = x < left ? left - x : (x > right ? x - right : 0)
            if (off <= distance) {
                best = i
                distance = off
            }
        }
        return best
    }

    function describe(row, mark) {
        const s = scenes[mark.scene]
        // While another report takes over, a choice can meet a course without its scene.
        if (!s) {
            return ""
        }
        return texts.t(s.length === "1" ? "report.courseBlock.one" : "report.courseBlock")
            .replace("{figure}", row.name).replace("{number}", s.number).replace("{heading}", s.heading)
            .replace("{length}", s.length)
            .replace("{cue}", texts.t(mark.speaks ? "report.withSpeech" : "report.withoutSpeech"))
    }

    // The chosen row and the place of the chosen block in its marks.
    readonly property var chosenRow: rows.find(r => r.id === figure)
    readonly property int chosenMark: chosenRow ? chosenRow.marks.findIndex(m => (scenes[m.scene] || {}).id === scene) : -1
    readonly property string chosenText: chosenMark < 0 ? "" : describe(chosenRow, chosenRow.marks[chosenMark])

    function choose(row, mark) {
        figure = row.id
        scene = scenes[row.marks[mark].scene].id
        list.positionViewAtIndex(rows.indexOf(row), ListView.Contain)
    }

    function open(row, mark) {
        choose(row, mark)
        sceneRequested(scene)
    }

    // One row up or down: the block of that row nearest in the book to the chosen one.
    function stepRow(way) {
        const at = rows.findIndex(r => r.id === figure)
        const row = rows[at < 0 ? 0 : Math.max(0, Math.min(rows.length - 1, at + way))]
        if (!row) {
            return
        }
        const from = chosenMark < 0 ? 0 : chosenRow.marks[chosenMark].scene
        let best = 0
        for (let i = 1; i < row.marks.length; i++) {
            if (Math.abs(row.marks[i].scene - from) < Math.abs(row.marks[best].scene - from)) {
                best = i
            }
        }
        choose(row, best)
    }

    function stepMark(to) {
        if (chosenMark < 0) {
            stepRow(0)
            return
        }
        choose(chosenRow, Math.max(0, Math.min(chosenRow.marks.length - 1, to)))
    }

    KanteLegend {
        objectName: "courseLegend"
        Layout.fillWidth: true
        model: [{ color: KanteStyle.accentColor, text: chart.texts.t("report.withSpeech") },
                { color: KanteStyle.textColor, text: chart.texts.t("report.withoutSpeech"), marker: "line" }]
    }

    // The axis: the numbers of the scenes where they start, and the heads of the two columns.
    Row {
        spacing: chart.gap

        Item { width: chart.nameWidth; height: 1 }

        KanteCanvas {
            id: axis
            objectName: "courseAxis"
            width: chart.chartWidth
            height: Kirigami.Units.gridUnit * 1.4
            repaintOn: [chart.scenes, chart.chartWidth]
            Accessible.ignored: true
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                const font = KanteStyle.smallFont
                const size = font.pixelSize > 0 ? font.pixelSize + "px" : font.pointSize + "pt"
                ctx.font = size + " \"" + font.family + "\", sans-serif"
                ctx.fillStyle = KanteStyle.mutedTextColor
                ctx.textBaseline = "top"

                // A number that would run into the one before it is left out.
                let free = 0
                for (let i = 0; i < chart.scenes.length; i++) {
                    const number = chart.scenes[i].number
                    const x = chart.xOf(i)
                    const end = x + ctx.measureText(number).width
                    if (x < free || end > width) {
                        continue
                    }
                    ctx.fillText(number, x, 0)
                    ctx.fillRect(x, height - 3, 1, 3)
                    free = end + chart.gap
                }
            }
        }

        QQC2.Label {
            width: chart.countWidth
            text: chart.texts.t("report.scenes")
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
            elide: Text.ElideRight
        }
        QQC2.Label {
            width: chart.pauseWidth
            text: chart.texts.t("report.longestPause")
            font: KanteStyle.smallFont
            color: KanteStyle.mutedTextColor
            wrapMode: Text.Wrap
        }
    }

    ListView {
        id: list
        objectName: "courseRows"
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        model: chart.rows.length
        QQC2.ScrollBar.vertical: QQC2.ScrollBar {}
        activeFocusOnTab: true
        keyNavigationEnabled: false
        Accessible.role: Accessible.Table
        Accessible.name: chart.texts.t("report.verlauf")
        Accessible.description: chart.chosenText

        onActiveFocusChanged: if (activeFocus && chart.chosenMark < 0) chart.stepRow(0)

        Keys.onPressed: event => {
            const actions = {}
            actions[Qt.Key_Up] = () => chart.stepRow(-1)
            actions[Qt.Key_Down] = () => chart.stepRow(1)
            actions[Qt.Key_Left] = () => chart.stepMark(chart.chosenMark - 1)
            actions[Qt.Key_Right] = () => chart.stepMark(chart.chosenMark + 1)
            actions[Qt.Key_Home] = () => chart.stepMark(0)
            actions[Qt.Key_End] = () => chart.stepMark(Number.MAX_SAFE_INTEGER)
            if (chart.chosenMark >= 0) {
                actions[Qt.Key_Return] = () => chart.sceneRequested(chart.scene)
                actions[Qt.Key_Enter] = actions[Qt.Key_Return]
                actions[Qt.Key_Escape] = () => { chart.figure = ""; chart.scene = "" }
            }
            if (actions[event.key] === undefined) {
                return
            }
            actions[event.key]()
            event.accepted = true
        }

        Rectangle {
            anchors.fill: parent
            visible: list.activeFocus
            color: "transparent"
            border.width: KanteStyle.borderWidth
            border.color: KanteStyle.focusColor
            z: 1
        }

        delegate: Item {
            id: line
            required property int index
            objectName: "courseRow"
            readonly property var row: chart.rows[index] || ({ id: "", name: "", pause: "", marks: [] })
            /// The chosen block if it is in this row, else -1: only that row is drawn again.
            readonly property int chosen: row.id === chart.figure ? chart.chosenMark : -1
            width: ListView.view.width
            height: chart.rowHeight
            Accessible.role: Accessible.Row
            Accessible.name: chart.texts.t(row.marks.length === 1 ? "report.courseRow.one" : "report.courseRow")
                .replace("{figure}", row.name)
                .replace("{count}", row.marks.length).replace("{pause}", row.pause)

            Row {
                height: parent.height
                spacing: chart.gap

                QQC2.Label {
                    width: chart.nameWidth
                    anchors.verticalCenter: parent.verticalCenter
                    text: line.row.name
                    elide: Text.ElideRight
                    color: KanteStyle.textColor
                }

                KanteCanvas {
                    id: blocks
                    objectName: "courseBlocks"
                    width: chart.chartWidth
                    height: parent.height
                    repaintOn: [line.row, line.chosen, chart.starts, chart.chartWidth]

                    /// The mark under the pointer; -1 for none.
                    property int hovered: -1

                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.reset()
                        const top = (height - chart.speechHeight) / 2
                        const bottom = top + chart.speechHeight

                        line.row.marks.forEach(mark => {
                            const x = chart.xOf(mark.scene)
                            const wide = chart.xOf(mark.scene + 1) - x
                            // A gap between blocks wide enough to lose a pixel.
                            const w = wide > 3 ? wide - 1 : Math.max(1, wide)
                            const h = mark.speaks ? chart.speechHeight : chart.silentHeight
                            ctx.fillStyle = mark.speaks ? KanteStyle.accentColor : KanteStyle.textColor
                            ctx.fillRect(x, bottom - h, w, h)
                        })

                        const chosen = line.row.marks[line.chosen]
                        if (chosen) {
                            const x = chart.xOf(chosen.scene)
                            ctx.strokeStyle = KanteStyle.focusColor
                            ctx.lineWidth = 2
                            ctx.strokeRect(x - 1, top - 2, Math.max(3, chart.xOf(chosen.scene + 1) - x + 1), chart.speechHeight + 4)
                        }
                    }

                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: blocks.hovered < 0 ? Qt.ArrowCursor : Qt.PointingHandCursor
                        onPositionChanged: mouse => blocks.hovered = chart.markAt(line.row, mouse.x)
                        onExited: blocks.hovered = -1
                        onClicked: mouse => {
                            const at = chart.markAt(line.row, mouse.x)
                            if (at >= 0) {
                                chart.open(line.row, at)
                            }
                        }
                    }

                    KanteHoverTip {
                        objectName: "courseTip"
                        text: blocks.hovered >= 0 && line.row.marks[blocks.hovered]
                            ? chart.describe(line.row, line.row.marks[blocks.hovered]) : ""
                    }
                }

                QQC2.Label {
                    width: chart.countWidth
                    anchors.verticalCenter: parent.verticalCenter
                    text: line.row.marks.length
                    color: KanteStyle.textColor
                }
                QQC2.Label {
                    width: chart.pauseWidth
                    anchors.verticalCenter: parent.verticalCenter
                    text: line.row.pause
                    color: KanteStyle.textColor
                }
            }

            Rectangle {
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: 1
                color: KanteStyle.ruleColor
            }
        }
    }

    QQC2.Label {
        objectName: "courseNoMatch"
        visible: chart.rows.length === 0
        color: KanteStyle.mutedTextColor
        text: chart.texts.t("report.viewNoMatch")
    }

    // The chosen block in words, for those who do not point.
    QQC2.Label {
        objectName: "courseChosen"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.textColor
        text: chart.chosenText
    }
}
