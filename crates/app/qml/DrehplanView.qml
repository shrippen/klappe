import QtCore
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData
import "ScheduleData.js" as ScheduleData

// D-79 (planung/DESIGN.md): the shooting schedule module (the module bar). The days from top to
// bottom, each with its head and its strips in shooting order; the scenes on no day to the right,
// a column that folds to its grip when the window is not wide (D-50).
//
//  ┌ [★ Fassung A ▾] ⋮                  [Drehtag anlegen] ┬ NICHT DISPONIERT (2) ┬─┐
//  │ Drehtag 1 · 15.03.2027 · Unit 1 · 2 Szenen …      ⋮ │ 2  INT TAG  HOF      │ │
//  │ ▇ 1  INT  TAG   SAAL                  1 3/8  1, 2   │ 5  EXT NACHT TOR     │ │
//  │ ▇ Umzug  Burghof  0:30                                   │                      │ │
//  └─────────────────────────────────────────────────────┴──────────────────────┴─┘
// Rough plan, splitting and the order of the scenes on no day are asked for by `planDialog`
// (N-03, N-05); "Buchfolge" shows all scenes in book order instead (`ScheduleBook`).
// A strip is dragged within a day, to another day, on and off the scenes on no day; Alt and the
// arrows and the menu do the same. Each move is one `ScheduleEdit`, one undo step. The session
// works out what shows (`scheduleJson`), only while the module is in view.
Item {
    id: view

    required property var texts
    required property var controller
    /// The width the step is judged by: the window's (D-09).
    property real tierWidth: width

    /// The version asked for; "" for the active one.
    property string versionId: ""
    property var versions: []
    /// The version on view, as `scheduleJson` has it; null without any.
    property var shown: null
    readonly property var days: ScheduleData.placed(shown ? shown.days : [])
    readonly property var open: shown ? shown.unscheduled : []
    /// The day last focused: where a scene goes on Alt+Left.
    property string currentDay: ""
    /// The scenes in book order are shown instead of the board.
    property bool bookOrder: false
    /// The sort keys of the scenes on no day, kept per project folder.
    readonly property var openSort: (JSON.parse(store.openSorts)[folder] || [])
    readonly property string folder: ProjectData.of(controller.projectJson).folder?.path ?? ""
    property var choices: ({ sort_keys: [], rough_sort: [], measures: [] })

    /// The strip under the mouse while it is dragged, and where it would go.
    property var dragged: null
    /// The drag of this press has ended: moving on starts no other.
    property bool dragOver: false
    property var spot: null
    property point pointer

    readonly property int wideMin: 1400
    readonly property bool wide: tierWidth >= wideMin
    /// The column of the scenes on no day is folded to its grip.
    readonly property bool openFolded: wide ? store.openFolded : store.openFoldedCompact
    readonly property real openWidth: Kirigami.Units.gridUnit * 20

    property string _json: ""

    function reload() {
        if (!visible || !controller.loaded) {
            return
        }
        const json = controller.scheduleJson(versionId, JSON.stringify(openSort))
        if (json === _json) {
            return
        }
        _json = json
        const board = json ? JSON.parse(json) : { versions: [], shown: null }
        versions = board.versions
        shown = board.shown
        choices = board.choices || choices
        versionId = shown ? shown.id : ""
        dayList.fill(ScheduleData.dayRows(shown))
        openList.fill(ScheduleData.openRows(shown))
        bookList.fill(ScheduleData.bookRows(texts, shown))
    }

    onOpenSortChanged: reload()

    onVisibleChanged: reload()
    onVersionIdChanged: reload()
    Component.onCompleted: reload()
    Connections {
        target: view.controller
        function onSessionRevisionChanged() {
            view.cancelDrag()
            view.reload()
        }
    }

    // --- The edits. ---

    // Sends the `ScheduleEdit` `name` with `fields` to the version on view.
    function change(name, fields) {
        const edit = {}
        edit[name] = Object.assign(shown ? { schedule: shown.id } : {}, fields)
        const done = controller.editSchedule(JSON.stringify(edit))
        reload()
        return done
    }

    // A new or copied version is the one on view afterwards.
    function addVersion(name, from) {
        return makeVersion(from === "" ? { AddSchedule: { name: name } }
                                       : { CopySchedule: { schedule: from, name: name } })
    }

    function makeVersion(edit) {
        const before = versions.map(v => v.id)
        if (!controller.editSchedule(JSON.stringify(edit))) {
            return false
        }
        const now = JSON.parse(controller.scheduleJson("", "[]")).versions
        versionId = now.find(v => !before.includes(v.id)).id
        reload()
        return true
    }

    // `Fassung 3` for the third version, or the next number no version has.
    function freeName() {
        const taken = versions.map(v => v.name.toLowerCase())
        let n = versions.length + 1
        while (taken.includes(texts.t("schedule.newName", { n: n }).toLowerCase())) {
            n++
        }

        return texts.t("schedule.newName", { n: n })
    }

    function askVersion(what) {
        switch (what) {
        case "new":
            dialogs.askName(texts.t("schedule.new"), freeName(),
                            name => addVersion(name, ""))
            break
        case "copy":
            dialogs.askName(texts.t("schedule.copy"), texts.t("schedule.copyName", { name: shown.name }),
                            name => addVersion(name, shown.id))
            break
        case "rough":
            planDialog.askRough(edit => makeVersion(edit))
            break
        case "split":
            planDialog.askSplit(shown.id, edit => {
                const done = controller.editSchedule(JSON.stringify(edit))
                reload()
                return done
            })
            break
        case "rename":
            dialogs.askName(texts.t("schedule.rename"), shown.name, name => change("RenameSchedule", { name: name }))
            break
        case "activate":
            change("ActivateSchedule", {})
            break
        case "remove":
            change("RemoveSchedule", {})
            break
        }
    }

    function sortOpen(keys) {
        const all = JSON.parse(store.openSorts)
        all[folder] = keys
        store.openSorts = JSON.stringify(all)
    }

    // From the book order to the strip of `scene` on the board.
    function jump(scene) {
        controller.selectScene(scene)
        bookOrder = false
        // A scene on no day shows only in the open column.
        if (openFolded && open.some(r => r.scene === scene)) {
            toggleOpen()
        }
        Qt.callLater(() => {
            const test = r => r.key === "scene:" + scene
            if (!dayList.focusRow(test)) {
                openList.focusRow(test)
            }
        })
    }

    // Folds or unfolds the column of the scenes on no day, kept per width.
    function toggleOpen() {
        if (wide) {
            store.openFolded = !openFolded
        } else {
            store.openFoldedCompact = !openFolded
        }
    }

    // A day at the end, for the unit of the last one; its date is set later.
    function addDay() {
        const unit = days.length > 0 ? days[days.length - 1].unit : 1
        change("AddDay", { date: null, unit: unit })
    }

    function editDay(day) {
        dialogs.askDay(day, (date, unit, kind) => change("EditDay", { day: day.id, date: date, unit: unit, kind: kind }))
    }

    function moveDay(day, at) {
        change("MoveDay", { day: day, at: at })
    }

    // One place up or down among the days; the focus goes with the day.
    function nudgeDay(day, by) {
        const to = days.findIndex(d => d.id === day) + by
        if (to < 0 || to >= days.length) {
            return
        }
        moveDay(day, to)
        dayList.focusRow(r => r.kind === "day" && r.day === day)
    }

    function removeDay(day) {
        change("RemoveDay", { day: day })
    }

    function lengthOf(day) {
        const found = days.find(d => d.id === day)
        return found ? found.strips.length : 0
    }

    // A free line of `kind` before the `at`th strip of `day`, asked for first.
    function addLine(kind, day, at) {
        dialogs.askLine(kind, {}, line => change("AddLine", Object.assign({ day: day, at: at, kind: kind }, line)))
    }

    function editLine(source) {
        dialogs.askLine(source.kind, source,
                        line => change("EditLine", Object.assign({ day: source.day, at: source.at }, line)))
    }

    // Keeps the free line, to insert it again.
    function remember(source) {
        change("RememberLine", { day: source.day, at: source.at })
    }

    function insertTemplate(template, day, at) {
        change("InsertLineTemplate", { day: day, at: at, template: template })
    }

    function forgetTemplate(template) {
        change("RemoveLineTemplate", { template: template })
    }

    // Puts the strip `source` before the `insert`th strip of `day` (as the board shows it now);
    // nothing where it stands already.
    function move(source, day, insert) {
        if (source.day === "") {
            change("PlaceStrip", { day: day, at: insert, strip: { kind: "scene", scene: source.scene } })
            return
        }
        const at = ScheduleData.landing(source, day, insert)
        if (day === source.day && at === source.at) {
            return
        }
        change("MoveStrip", { day: source.day, from: source.at, to_day: day, at: at })
    }

    // Off its day: a scene becomes unscheduled, a free line is gone.
    function remove(source) {
        if (source.day !== "") {
            change("RemoveStrip", { day: source.day, at: source.at })
        }
    }

    // To the end of the `index`th day.
    function sendTo(source, index) {
        const day = days[index]
        if (day && day.id !== source.day) {
            move(source, day.id, day.strips.length)
            // `day` is from before the move: the strip is behind its strips.
            focusStrip(source, day.id, day.strips.length)
        }
    }

    // One place up or down; past the end of a day into the next one.
    function nudge(source, by) {
        const index = days.findIndex(d => d.id === source.day)
        if (index < 0) {
            return
        }
        const to = source.at + by
        if (to >= 0 && to < days[index].strips.length) {
            move(source, source.day, by > 0 ? to + 1 : to)
            focusStrip(source, source.day, to)
            return
        }
        const next = days[index + by]
        if (!next) {
            return
        }
        const at = by < 0 ? next.strips.length : 0
        move(source, next.id, at)
        focusStrip(source, next.id, at)
    }

    // The focus follows a strip moved by key: a scene by its id, a free line by its place.
    function focusStrip(source, day, at) {
        if (day === "") {
            openList.focusRow(r => r.key === "scene:" + source.scene)
            return
        }
        dayList.focusRow(r => source.kind === "scene" ? r.key === "scene:" + source.scene
                                                      : r.day === day && r.at === at && r.kind === source.kind)
    }

    // A click: the scene of the strip is the one on view.
    function pick(source) {
        if (source.kind === "scene") {
            controller.selectScene(source.scene)
        }
    }

    function stripMenu(source, at) {
        menus.forStrip(source, at)
    }

    function dayMenu(day, at) {
        menus.forDay(day, at)
    }

    // --- The keys. ---

    /// Keys a strip takes before the window's shortcuts.
    function takes(key) {
        return [Qt.Key_Up, Qt.Key_Down, Qt.Key_Left, Qt.Key_Right, Qt.Key_Delete, Qt.Key_Backspace,
                Qt.Key_Space, Qt.Key_Return, Qt.Key_Enter, Qt.Key_Menu, Qt.Key_Escape].includes(key)
    }

    // Delete and the menu take the strip off its day; the focus stays in the board.
    function removeKeyed(source) {
        remove(source)
        // A scene shows again among those on no day, if they are in view; a free line is gone.
        if (source.day !== "" && (openFolded || source.kind !== "scene")) {
            focusPlace(source.day, source.at)
            return
        }
        focusStrip(source, "", 0)
    }

    // The focus on the strip now at `at` of `day` or the last before; on an emptied day's head.
    function focusPlace(day, at) {
        const last = Math.min(at, lengthOf(day) - 1)
        if (!dayList.focusRow(r => r.day === day && r.at === last && r.kind !== "day" && r.kind !== "empty")) {
            dayList.focusRow(r => r.kind === "day" && r.day === day)
        }
    }

    // Alt and Right takes a scene off its day, Alt and Left puts one on the last focused day.
    function sideways(source, key) {
        if (key === Qt.Key_Right && source.kind === "scene" && source.day !== "") {
            removeKeyed(source)
            return
        }
        if (key === Qt.Key_Left && source.day === "" && days.length > 0) {
            sendTo(source, Math.max(0, days.findIndex(d => d.id === currentDay)))
        }
    }

    // Return: a free line is edited; a scene gets its menu, the way onto a day.
    function entered(source, item) {
        if (source.kind !== "scene") {
            editLine(source)
            return
        }
        pick(source)
        stripMenu(source, item)
    }

    // A key on the strip `source`, but Up and Down (the list's); true when it did something.
    function keyed(source, event, item) {
        switch (event.key) {
        case Qt.Key_Delete:
        case Qt.Key_Backspace:
            removeKeyed(source)
            return true
        case Qt.Key_Left:
        case Qt.Key_Right:
            if (!(event.modifiers & Qt.AltModifier)) {
                return false
            }
            sideways(source, event.key)
            return true
        case Qt.Key_Return:
        case Qt.Key_Enter:
            entered(source, item)
            return true
        case Qt.Key_Space:
            pick(source)
            return true
        case Qt.Key_Menu:
            stripMenu(source, item)
            return true
        case Qt.Key_F10:
            if (!(event.modifiers & Qt.ShiftModifier)) {
                return false
            }
            stripMenu(source, item)
            return true
        case Qt.Key_Escape:
            cancelDrag()
            return true
        }
        return false
    }

    // --- Dragging. ---

    // Whether `point` (in the board) lies over `item`.
    function over(item, point) {
        return item.visible && item.contains(item.mapFromItem(view, point.x, point.y))
    }

    function spotFor(point) {
        if (over(openColumn, point) || over(grip, point)) {
            return { open: true }
        }
        if (!over(dayList, point)) {
            return null
        }
        return dayList.spotAt(dayList.mapFromItem(view, point.x, point.y))
    }

    // A press on a strip: a drag may start.
    function press() {
        dragOver = false
    }

    function dragTo(source, point) {
        if (dragOver) {
            return
        }
        dragged = source
        pointer = point
        spot = spotFor(point)
    }

    function drop() {
        const source = dragged
        const to = spot
        cancelDrag()
        if (!source || !to) {
            return
        }
        if (to.open) {
            if (source.kind === "scene") {
                remove(source)
            }
            return
        }
        move(source, to.day, to.insert)
        focusStrip(source, to.day, source.day === "" ? to.insert : ScheduleData.landing(source, to.day, to.insert))
    }

    // Also Escape, with the button still down.
    function cancelDrag() {
        dragOver = true
        dragged = null
        spot = null
    }

    // Near the top or bottom of the days the list scrolls under the dragged strip.
    Timer {
        interval: 30
        repeat: true
        running: view.dragged !== null
        onTriggered: {
            const at = dayList.mapFromItem(view, view.pointer.x, view.pointer.y)
            if (at.x < 0 || at.x > dayList.width) {
                return
            }
            const edge = Kirigami.Units.gridUnit * 2
            const by = at.y < edge ? -1 : (at.y > dayList.height - edge ? 1 : 0)
            const max = dayList.originY + Math.max(0, dayList.contentHeight - dayList.height)
            const next = Math.max(dayList.originY, Math.min(max, dayList.contentY + by * Kirigami.Units.gridUnit))
            if (by === 0 || next === dayList.contentY) {
                return
            }
            dayList.contentY = next
            // The scroll can break the drag off; no line may stay then.
            if (view.dragged) {
                view.spot = view.spotFor(view.pointer)
            }
        }
    }

    RowLayout {
        anchors.fill: parent
        spacing: 0

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                visible: view.shown !== null
                Layout.fillWidth: true

                ScheduleVersions {
                    objectName: "versions"
                    texts: view.texts
                    versions: view.versions
                    current: view.versionId
                    onPicked: id => view.versionId = id
                    onAsked: what => view.askVersion(what)
                }
                Item { Layout.fillWidth: true }
                KanteSwitch {
                    objectName: "bookOrder"
                    text: view.texts.t("schedule.bookOrder")
                    checked: view.bookOrder
                    onToggled: view.bookOrder = checked
                }
                KanteButton {
                    visible: !view.bookOrder
                    objectName: "addDay"
                    text: view.texts.t("schedule.addDay")
                    onClicked: view.addDay()
                }
            }

            KanteEmptyState {
                objectName: "noSchedule"
                visible: view.shown === null
                Layout.fillWidth: true
                Layout.maximumWidth: Kirigami.Units.gridUnit * 24
                title: view.texts.t("schedule.none")
                text: view.texts.t("schedule.noneText")

                KanteButton {
                    objectName: "addSchedule"
                    text: view.texts.t("schedule.create")
                    onClicked: view.addVersion(view.texts.t("schedule.newName", { n: 1 }), "")
                }
            }
            QQC2.Label {
                objectName: "noDays"
                visible: view.shown !== null && view.days.length === 0 && !view.bookOrder
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: view.texts.t("schedule.noDays")
            }
            ScheduleList {
                id: dayList
                objectName: "dayRows"
                visible: view.shown !== null && !view.bookOrder
                Layout.fillWidth: true
                Layout.fillHeight: true
                texts: view.texts
                controller: view.controller
                board: view
                Accessible.name: view.texts.t("module.schedule")
            }
            ScheduleBook {
                id: bookList
                objectName: "bookRows"
                visible: view.shown !== null && view.bookOrder
                Layout.fillWidth: true
                Layout.fillHeight: true
                texts: view.texts
                controller: view.controller
                Accessible.name: view.texts.t("schedule.bookOrder")
                onPicked: scene => view.controller.selectScene(scene)
                onJumped: scene => view.jump(scene)
            }
            Item { visible: view.shown === null; Layout.fillHeight: true }
        }

        Kirigami.Separator { visible: view.shown !== null && !view.bookOrder; Layout.fillHeight: true }

        ColumnLayout {
            id: openColumn
            objectName: "openColumn"
            visible: view.shown !== null && !view.openFolded && !view.bookOrder
            Layout.fillHeight: true
            Layout.preferredWidth: view.openWidth
            Layout.maximumWidth: view.openWidth
            Layout.margins: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: view.texts.t("schedule.open", { n: view.open.length }) }
            KanteButton {
                objectName: "sortOpen"
                Layout.fillWidth: true
                text: view.openSort.length === 0 ? view.texts.t("schedule.sortOpen")
                    : view.texts.t("schedule.sortOpenOn",
                                   { keys: view.openSort.map(k => view.texts.t("schedule.sort." + k)).join(", ") })
                onClicked: planDialog.askSort(view.openSort, keys => view.sortOpen(keys))
            }
            QQC2.Label {
                objectName: "allScheduled"
                visible: view.open.length === 0
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: view.texts.t("schedule.allScheduled")
            }
            ScheduleList {
                id: openList
                objectName: "openRows"
                Layout.fillWidth: true
                Layout.fillHeight: true
                texts: view.texts
                controller: view.controller
                board: view
                Accessible.name: view.texts.t("schedule.open", { n: view.open.length })
            }
        }

        KanteEdgeGrip {
            id: grip
            objectName: "openGrip"
            visible: view.shown !== null && !view.bookOrder
            Layout.fillHeight: true
            edge: Qt.RightEdge
            iconSource: "view-list-text"
            title: view.texts.t("schedule.openTitle")
            expanded: !view.openFolded
            expandText: view.texts.t("layout.gripOpen")
            collapseText: view.texts.t("layout.gripFold")
            onToggled: view.toggleOpen()
        }
    }

    // Where the dragged strip would go: a line between the strips, a frame around the column.
    Rectangle {
        objectName: "dropLine"
        readonly property var origin: view.spot && !view.spot.open ? dayList.mapToItem(view, 0, view.spot.y) : null
        visible: origin !== null
        x: origin ? origin.x : 0
        y: origin ? origin.y - height / 2 : 0
        width: dayList.rowWidth
        height: Kirigami.Units.smallSpacing / 2
        color: KanteStyle.focusColor
    }
    Rectangle {
        objectName: "dropOpen"
        readonly property Item target: openColumn.visible ? openColumn : grip
        readonly property var origin: view.spot && view.spot.open ? target.mapToItem(view, 0, 0) : null
        visible: origin !== null && view.dragged !== null && view.dragged.kind === "scene"
        x: origin ? origin.x : 0
        y: origin ? origin.y : 0
        width: target.width
        height: target.height
        color: "transparent"
        border.width: 2
        border.color: KanteStyle.focusColor
    }
    // What is dragged, at the pointer.
    Rectangle {
        objectName: "dragGhost"
        visible: view.dragged !== null
        x: view.pointer.x + Kirigami.Units.largeSpacing
        y: view.pointer.y + Kirigami.Units.largeSpacing
        width: ghost.implicitWidth + Kirigami.Units.largeSpacing * 2
        height: ghost.implicitHeight + Kirigami.Units.smallSpacing * 2
        color: KanteStyle.cardColor
        border.width: 1
        border.color: KanteStyle.focusColor

        Text {
            id: ghost
            anchors.centerIn: parent
            text: view.dragged ? (view.dragged.number + " " + view.dragged.title).trim() : ""
            textFormat: Text.PlainText
            color: KanteStyle.textColor
            font: KanteStyle.defaultFont
        }
    }

    ScheduleMenus {
        id: menus
        texts: view.texts
        board: view
    }
    ScheduleDialogs {
        id: dialogs
        objectName: "dialogs"
        texts: view.texts
        controller: view.controller
    }

    SchedulePlanDialog {
        id: planDialog
        objectName: "planDialogs"
        texts: view.texts
        controller: view.controller
        choices: view.choices
    }

    // The column's fold stays over a restart; a window that is not wide starts folded (D-50).
    Settings {
        id: store
        category: "schedule"
        property bool openFolded: false
        property bool openFoldedCompact: true
        /// `{ folder: [sort key, …] }` of the scenes on no day.
        property string openSorts: "{}"
    }
}
