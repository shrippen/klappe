import QtQuick
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// D-79: one of the two lists of the board: the days with their strips, or the scenes on no day.
// The rows are kept by key (`fill`), so a change redraws what changed and the list stays where
// it is. A strip is dragged with the mouse and moved with Alt and the arrows; the board moves it.
KanteListView {
    id: list

    required property var texts
    required property var controller
    /// The board (DrehplanView): it drags, moves and asks.
    required property var board

    // Fills the list with `rows` (ScheduleData).
    function fill(rows) {
        ListRows.follow(entries, rows)
    }

    // The item of the row `index`, made if need be.
    function rowAt(index) {
        positionViewAtIndex(index, ListView.Contain)
        forceLayout()
        return itemAtIndex(index)
    }

    // The focus on the row for which `test` holds; false without one.
    function focusRow(test) {
        for (let i = 0; i < entries.count; i++) {
            if (test(entries.get(i))) {
                rowAt(i)?.forceActiveFocus()
                return true
            }
        }
        return false
    }

    // Up and Down: the focus steps from strip to strip, over the days' heads and empty lines.
    function step(from, by) {
        for (let to = from + by; to >= 0 && to < entries.count; to += by) {
            const kind = entries.get(to).kind
            if (kind !== "day" && kind !== "empty") {
                rowAt(to)?.forceActiveFocus()
                return
            }
        }
    }

    // Where a strip dropped at `point` (in this list) goes: before the `insert`th strip of
    // `day`, `y` the line to draw there; null between nothing.
    function spotAt(point) {
        const gap = spacing + 1
        const x = width / 2
        const at = contentY + point.y
        let index = indexAt(x, at)
        if (index < 0) {
            index = indexAt(x, at + gap)
        }
        // Below the last row: the end of the last day.
        const below = index < 0 && at > contentHeight + originY
        index = below ? entries.count - 1 : index
        const item = index < 0 ? null : itemAtIndex(index)
        if (!item) {
            return null
        }

        const row = entries.get(index)
        const strip = row.kind !== "day" && row.kind !== "empty"
        const after = strip && (below || at > item.y + item.height / 2)
        const insert = strip ? row.at + (after ? 1 : 0) : 0
        const edge = after || row.kind === "day" ? item.y + item.height : item.y
        return { day: row.day, insert: insert, y: edge - contentY }
    }

    // A buffer beyond any plan, in pixels.
    readonly property int keepAll: 1000000

    model: ListModel { id: entries }
    spacing: Kirigami.Units.smallSpacing / 2
    // A row's item stays its own: it is not handed on to another row.
    reuseItems: false

    // The dragged row holds the mouse, and the list destroys a row scrolled far out of view:
    // every row stays while a drag runs.
    Binding {
        target: list
        property: "cacheBuffer"
        value: list.keepAll
        when: list.board.dragged !== null
        restoreMode: Binding.RestoreBindingOrValue
    }

    delegate: FocusScope {
        id: entry

        required property string key
        required property string kind
        required property string day
        required property int at
        required property string payload
        required property int index

        readonly property var info: JSON.parse(payload)
        readonly property bool strip: kind !== "day" && kind !== "empty"
        /// The strip as a move names it.
        readonly property var source: ({ kind: kind, day: day, at: at, scene: info.scene || "",
                                         note: info.note || "", duration: info.duration || "",
                                         no_print: info.no_print === true })

        objectName: kind === "scene" ? "strip." + info.scene : (strip ? "note." + day + "." + at : kind + "." + day)
        width: ListView.view.rowWidth
        implicitHeight: content.item ? content.item.implicitHeight : 0
        height: implicitHeight
        activeFocusOnTab: strip
        Accessible.role: Accessible.ListItem
        Accessible.name: strip && content.item ? content.item.description : ""
        Accessible.description: kind === "day" && content.item ? content.item.warning : ""

        onActiveFocusChanged: {
            if (activeFocus && day !== "") {
                list.board.currentDay = day
            }
        }

        // The keys of a strip come before the window's shortcuts (Delete, Space, arrows).
        Keys.onShortcutOverride: event => event.accepted = list.board.takes(event.key)
        Keys.onPressed: event => {
            if (event.key === Qt.Key_Up || event.key === Qt.Key_Down) {
                const by = event.key === Qt.Key_Up ? -1 : 1
                if (!(event.modifiers & Qt.AltModifier)) {
                    list.step(entry.index, by)
                } else if (entry.strip) {
                    list.board.nudge(entry.source, by)
                } else if (entry.kind === "day") {
                    list.board.nudgeDay(entry.day, by)
                }
                event.accepted = true
                return
            }
            event.accepted = entry.strip && list.board.keyed(entry.source, event, entry)
        }

        Loader {
            id: content
            width: parent.width
            sourceComponent: entry.kind === "day" ? dayHead : (entry.kind === "empty" ? emptyDay : stripRow)
        }

        Component {
            id: dayHead
            ScheduleDayHead {
                texts: list.texts
                day: entry.info
                onMenuRequested: at => list.board.dayMenu(entry.info, at)
            }
        }
        Component {
            id: emptyDay
            Text {
                text: list.texts.t("schedule.emptyDay")
                color: KanteStyle.mutedTextColor
                font: KanteStyle.smallFont
                padding: Kirigami.Units.smallSpacing
            }
        }
        Component {
            id: stripRow
            ScheduleStrip {
                texts: list.texts
                info: entry.info
                current: entry.kind === "scene" && entry.info.scene === list.controller.sceneId
                opacity: list.board.dragged && list.board.dragged.key === entry.key ? KanteStyle.dimOpacity : 1

                // The focus ring, over the strip's colour.
                Rectangle {
                    anchors.fill: parent
                    visible: entry.activeFocus
                    color: "transparent"
                    border.width: 2
                    border.color: KanteStyle.focusColor
                }

                MouseArea {
                    id: mouse
                    property point start
                    anchors.fill: parent
                    acceptedButtons: Qt.LeftButton | Qt.RightButton
                    // The list must not take a drag for a flick.
                    preventStealing: true
                    onPressed: event => {
                        entry.forceActiveFocus()
                        list.board.press()
                        start = Qt.point(event.x, event.y)
                    }
                    onPositionChanged: event => {
                        if (!(pressedButtons & Qt.LeftButton)) {
                            return
                        }
                        const far = Math.hypot(event.x - start.x, event.y - start.y) > Qt.styleHints.startDragDistance
                        if (!list.board.dragged && !far) {
                            return
                        }
                        list.board.dragTo(Object.assign({ key: entry.key, title: parent.title,
                                                          number: entry.info.number || "" }, entry.source),
                                          mapToItem(list.board, event.x, event.y))
                    }
                    onReleased: event => {
                        if (list.board.dragged) {
                            list.board.drop()
                        } else if (list.board.dragOver) {
                            return
                        } else if (event.button === Qt.RightButton) {
                            list.board.stripMenu(entry.source, parent)
                        } else {
                            list.board.pick(entry.source)
                        }
                    }
                    onDoubleClicked: event => {
                        if (event.button === Qt.LeftButton && entry.kind !== "scene") {
                            list.board.editLine(entry.source)
                        }
                    }
                    onCanceled: list.board.cancelDrag()
                }
            }
        }
    }
}
