import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData
import "StrandData.js" as StrandData

// D-13: the list of every scene of the project, the same in each module. A row shows the number,
// the heading and small markers: its length in pages (`1 3/8`), T the scene is in the screenplay, P the number of its plans,
// S the number of its shots. A scene that is not in the screenplay is dimmed and says so. The
// scene on view is highlighted; a click shows it (`controller.selectScene`) and then tells the
// module with `picked`, so the screenplay view can move to its heading. The field above filters
// by number, heading, strand or stamp.
//
// K-43: a scene with strands has a second line, per strand a bar and its name (StrandLine); its
// stamp is a chip beside the heading, on the second line when the heading needs the room. Right
// click (or the menu key, Shift+F10) opens SceneMarkMenu.
//
// With an `outline` (DB-21, the screenplay view) the rows form a tree: a section row has an arrow
// (click, or Left and Right) that folds what is inside it and the total of its scenes' lengths;
// a synopsis is the pale second line of its scene or section; Alt+Up and Alt+Down ask to move the
// scene or the section with its block (`moveRequested`). Scenes without text stay below the tree.
// A filter shows the flat list. What is folded is remembered by the section's key, as in the terminal.
//
//  ┌ Szenen filtern ───────────┐
//  │ ▾ Akt I             1 3/8 │
//  │   Es beginnt.             │
//  │ 1   INT. SAAL  T P1 S5    │
//  │ 2   EXT. HOF   T          │
//  │     ▌Liebe ▌Erbe +2       │
//  │ ▸ Akt II            2     │
//  │ 3  INT. KELLER P2 S7      │  (dimmed, "nicht im Buch")
//  └───────────────────────────┘
ColumnLayout {
    id: list

    required property var texts
    required property var controller
    /// The lengths are of an older text than the one typed: shown pale (DN-02).
    property bool lengthsStale: false
    /// What the list shows of the text's outline (`scriptOutlineJson`, parsed, without what the
    /// folded sections hold); empty gives the flat list. Each section has a `key` and says if it
    /// is `folded`.
    property var outline: []
    /// The `key`s of the folded sections, as `{ key: true }`. The owner reads it to ask for the
    /// outline without what they hold.
    property var collapsed: ({})
    /// A row was clicked and its scene is on view: `{ id, number, heading, inBook, plans, shots }`;
    /// for a section row only `{ line }`, the line of its heading.
    signal picked(var scene)
    /// Alt+Up or Alt+Down on the scene or section whose heading is at text line `line`; `way` is
    /// `up` or `down`. The view moves the text, then calls `focusAt`.
    signal moveRequested(int line, string way)

    readonly property var scenes: ProjectData.of(controller.projectJson).scenes
    readonly property string _needle: filter.text.trim().toLowerCase()
    readonly property var shown: scenes.filter(s => _needle === "" || matches(s))

    // A tap on a section's arrow is in progress: the row's own click must not show the heading.
    property bool _arrowTapped: false
    readonly property bool tree: outline.length > 0 && _needle === ""
    readonly property var items: tree ? treeItems() : shown.map(s => ({ kind: "scene", depth: 0, scene: s }))

    // Stands for a row that is going while the rows change.
    readonly property var noItem: ({ kind: "scene", depth: 0, scene: { id: "", number: "", heading: "" } })

    // The rows, one key each: only rows that come are made and a moved row only moves, so a
    // change of the project keeps the scroll position and the focus.
    ListModel {
        id: rowKeys
    }

    function keyOf(item) {
        if (item.kind === "section") {
            return "section:" + item.key
        }
        return item.scene.id !== "" ? "scene:" + item.scene.id : "line:" + item.line
    }

    // The item that last had the focus: an inactive window has none.
    property Item lastFocus: null
    readonly property Item windowFocus: Window.activeFocusItem
    onWindowFocusChanged: {
        if (windowFocus && windowFocus !== Window.contentItem) {
            lastFocus = windowFocus
        }
    }

    // The key of the row that has the focus, or had it when the window was left; "" for none.
    // `focus` alone does not tell: a row keeps it when the filter or the text has taken over.
    function activeKey() {
        for (let i = 0; i < rowKeys.count; i++) {
            const row = rows.itemAtIndex(i)
            if (row && (row.activeFocus || (!windowActive && row === lastFocus && row.focus))) {
                return rowKeys.get(i).key
            }
        }
        return ""
    }

    // The row that had the focus when the menu opened, or was pressed since; the menu and its
    // dialogs hold the focus meanwhile.
    property string menuKey: ""

    function openMenu(scene, row, x, y) {
        menuKey = activeKey()
        markMenu.openFor(scene, row, x, y)
    }

    // The key that takes over from the row of `key`, which goes: the next one that stays, else
    // the one before.
    function heirOf(key, kept) {
        const old = []
        for (let i = 0; i < rowKeys.count; i++) {
            old.push(rowKeys.get(i).key)
        }
        const at = old.indexOf(key)
        return old.slice(at + 1).find(key => kept.has(key))
            ?? old.slice(0, at).reverse().find(key => kept.has(key))
    }

    // Removes the rows that are gone, then inserts the new ones and moves those out of place.
    function syncRows() {
        const next = items.map(item => keyOf(item))
        const kept = new Set(next)
        const busy = markMenu?.busy ?? false
        // A row still due to get the focus counts as the one that has it.
        const held = busy ? menuKey : (focusHeir || activeKey())
        const heir = held === "" || kept.has(held) ? held : (heirOf(held, kept) ?? "")

        const present = new Set()
        for (let i = rowKeys.count - 1; i >= 0; i--) {
            const key = rowKeys.get(i).key
            if (kept.has(key)) {
                present.add(key)
            } else {
                rowKeys.remove(i)
            }
        }
        for (let i = 0; i < next.length; i++) {
            placeRow(i, next, present)
        }

        if (busy) {
            menuKey = heir
        }
        // In an inactive window a row that stays is left alone, not scrolled back into view.
        if (heir !== "" && (heir !== held || windowActive)) {
            focusHeir = heir
            handOn()
        }
    }

    // The key of the row the focus is due to; "" for none.
    property string focusHeir: ""

    // The row last pressed: while it is, a click may still choose it.
    property Item pressedRow: null

    readonly property bool windowActive: Window.active
    onWindowActiveChanged: Qt.callLater(list.handOn)

    // Gives that row the focus, unless it has it. Not under the menu or a dialog: closing, they
    // give it back to the row that is gone, so this waits for them, for a press to end and for
    // the window: only when active does it tell whether something else took the focus.
    function handOn() {
        if (focusHeir === "" || markMenu.busy || pressedRow?.pressed || !windowActive) {
            return
        }
        const at = items.findIndex(item => keyOf(item) === focusHeir)
        focusHeir = ""
        // A click on the filter or the text closed the menu: the focus stays there.
        if (at < 0 || focusElsewhere()) {
            return
        }
        rows.forceLayout()
        if (rows.itemAtIndex(at)?.activeFocus) {
            return
        }
        rows.positionViewAtIndex(at, ListView.Contain)
        rows.forceLayout()
        rows.itemAtIndex(at)?.forceActiveFocus()
    }

    // Whether a control outside the rows has the focus; what is around the rows does not count.
    function focusElsewhere() {
        const focused = list.Window.activeFocusItem
        if (!focused) {
            return false
        }
        for (let item = focused; item; item = item.parent) {
            if (item === rows) {
                return false
            }
        }
        for (let item = rows.parent; item; item = item.parent) {
            if (item === focused) {
                return false
            }
        }
        return true
    }

    // Puts the row of `next[i]` at `i`; the rows before are in place.
    function placeRow(i, next, present) {
        const here = i < rowKeys.count ? rowKeys.get(i).key : ""
        if (here === next[i]) {
            return
        }
        if (!present.has(next[i])) {
            rowKeys.insert(i, { key: next[i] })
            return
        }
        // The row here went down (one move), or the wanted one came up.
        if (i + 1 < rowKeys.count && rowKeys.get(i + 1).key === next[i] && next[i + 1] !== here) {
            rowKeys.move(i, Math.min(next.indexOf(here), rowKeys.count - 1), 1)
            return
        }
        for (let j = i + 1; j < rowKeys.count; j++) {
            if (rowKeys.get(j).key === next[i]) {
                // A block comes in one move: row by row the view lays out anew each time,
                // seconds for 100 rows.
                let n = 1
                while (j + n < rowKeys.count && rowKeys.get(j + n).key === next[i + n]) {
                    n++
                }
                rowKeys.move(j, i, n)
                return
            }
        }
    }

    onItemsChanged: syncRows()
    Component.onCompleted: syncRows()

    spacing: Kirigami.Units.smallSpacing

    // The child of `item` named `name`, at any depth.
    function childNamed(item, name) {
        for (const child of item.children) {
            const found = child.objectName === name ? child : childNamed(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    FontMetrics {
        id: noteMetrics
        font: KanteStyle.smallFont
    }

    FontMetrics {
        id: headingMetrics
        font: KanteStyle.defaultFont
    }

    FontMetrics {
        id: figureMetrics
        font: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, false)
    }

    // The width a stamp takes in full (StampTag), at most five grid units.
    function stampWidth(stamp) {
        const full = Math.ceil(figureMetrics.advanceWidth(stamp)) + KanteStyle.unit(12) + 1
        return Math.min(full, Kirigami.Units.gridUnit * 5)
    }

    // Whether the filter's text is in the scene's number, heading, stamp or a strand's name.
    function matches(scene) {
        const words = [scene.number, scene.heading, scene.stamp ?? ""]
            .concat((scene.strands ?? []).map(s => s.name))
        return words.some(w => w.toLowerCase().includes(_needle))
    }

    // The row of the project for the scene whose heading is at text line `line`. Without one
    // (the register does not hold it yet) a row of the outline's own.
    function sceneAt(entry, byLine) {
        return byLine[entry.line] ?? { id: "", number: entry.number ?? "", heading: entry.text,
                                       inBook: true, plans: 0, shots: 0, line: entry.line, length: entry.length }
    }

    // The rows of the tree: the outline's sections and scenes (it holds what is to be shown), a
    // synopsis put on the entry above it; the scenes the text does not have below.
    function treeItems() {
        const byLine = {}
        for (const s of scenes) {
            if (typeof s.line === "number") {
                byLine[s.line] = s
            }
        }

        const out = []
        let above = null
        for (const e of outline) {
            if (e.kind === "synopsis") {
                if (above) {
                    above.synopsis = above.synopsis === "" ? e.text : above.synopsis + " " + e.text
                }
                continue
            }

            const item = { kind: e.kind, depth: e.depth, line: e.line, text: e.text, length: e.length, synopsis: "" }
            if (e.kind === "section") {
                item.key = e.key
                item.folded = e.folded
            } else {
                item.scene = sceneAt(e, byLine)
            }
            out.push(item)
            above = item
        }

        return out.concat(scenes.filter(s => !s.inBook).map(s => ({ kind: "scene", depth: 0, scene: s })))
    }

    // What the row's meta figure holds: "T P1 S5", each part only when it applies.
    function marks(scene) {
        const parts = []
        if (scene.inBook) {
            parts.push(texts.t("scenelist.markText"))
        }
        if (scene.plans > 0) {
            parts.push(texts.t("scenelist.markPlan") + scene.plans)
        }
        if (scene.shots > 0) {
            parts.push(texts.t("scenelist.markShots") + scene.shots)
        }
        return parts.join(" ")
    }

    // What a screen reader says of a row: all the row shows, the second line and the markers too.
    function describe(scene) {
        const text = scene.heading !== "" ? scene.number + " " + scene.heading : scene.number
        const book = texts.t(scene.inBook ? "scenelist.inBook" : "scene.notInBook")

        const all = [text, book, texts.t("scenelist.marks", { plans: scene.plans, shots: scene.shots })]
        if (scene.length) {
            all.push(texts.t("scenelist.length", { length: scene.length }))
        }
        all.push(StrandData.stamped(texts, scene.stamp ?? ""))
        return all.filter(s => s !== "").join(", ")
    }

    // What a screen reader says of a section row.
    function describeSection(item) {
        const all = [item.text, texts.t("scenelist.section"),
                     texts.t(item.folded ? "scenelist.closed" : "scenelist.open")]
        if (item.length !== "") {
            all.push(texts.t("scenelist.length", { length: item.length }))
        }
        return all.join(", ")
    }

    // Folds or unfolds the section row `item`; the focus stays on it.
    function setFolded(item, folded) {
        const next = Object.assign({}, collapsed)
        if (folded) {
            next[item.key] = true
        } else {
            delete next[item.key]
        }
        collapsed = next
        focusAt(item.line)
    }

    // Takes the folded `keys` as the text now names them (`refoldOutline`), in place: without a
    // signal, as the owner reads the outline with them.
    function carry(keys) {
        for (const key in collapsed) {
            delete collapsed[key]
        }
        for (const key of keys) {
            collapsed[key] = true
        }
    }

    // Opens the sections with these `key`s (a block moved into them stays on screen).
    function unfold(keys) {
        const next = Object.assign({}, collapsed)
        for (const key of keys) {
            delete next[key]
        }
        collapsed = next
    }

    // Left and Right on a row: Right opens a folded section, Left folds an open one; Left on
    // anything else goes to the section around it, as in a tree.
    function foldKeyed(item, index, way) {
        if (!tree) {
            return
        }
        const section = item.kind === "section"
        if (section && way === "open" && item.folded) {
            setFolded(item, false)
        } else if (section && way === "close" && !item.folded) {
            setFolded(item, true)
        } else if (way === "close") {
            const parent = items.slice(0, index).reverse().find(i => i.kind === "section" && i.depth < item.depth)
            if (parent) {
                focusAt(parent.line)
            }
        }
    }

    // Up and Down: the focus steps; with Alt the scene or section moves in the book (DB-21).
    function arrowKeyed(event, item, index, by) {
        event.accepted = true
        if (!(event.modifiers & Qt.AltModifier)) {
            step(index, by)
            return
        }
        if (tree && typeof item.line === "number") {
            moveRequested(item.line, by < 0 ? "up" : "down")
        }
    }

    // The focus on the row of the heading at text line `line`, after the rows were made anew.
    function focusAt(line) {
        const at = items.findIndex(i => i.line === line)
        if (at < 0) {
            return
        }
        rows.positionViewAtIndex(at, ListView.Contain)
        rows.forceLayout()
        rows.itemAtIndex(at)?.forceActiveFocus()
    }

    // Arrow keys: the focus moves from row to row and the view follows; up from the first row
    // goes back to the filter field.
    function step(from, by) {
        const to = from + by
        if (to < 0) {
            filter.forceActiveFocus()
            return
        }
        if (to >= rows.count) {
            return
        }
        rows.positionViewAtIndex(to, ListView.Contain)
        // The row may not be made yet: a view creates its rows on its next layout.
        rows.forceLayout()
        rows.itemAtIndex(to).forceActiveFocus()
    }

    KanteTextField {
        id: filter
        objectName: "sceneFilter"
        visible: list.scenes.length > 0
        Layout.fillWidth: true
        placeholderText: list.texts.t("scenelist.filter")
        Accessible.name: list.texts.t("scenelist.filter")
        Keys.onDownPressed: list.step(-1, 1)
    }

    QQC2.Label {
        objectName: "noScenes"
        visible: list.scenes.length === 0
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: list.texts.t("screenplay.noScenes")
    }

    QQC2.Label {
        objectName: "noMatch"
        visible: list.scenes.length > 0 && list.shown.length === 0
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: list.texts.t("scenelist.noMatch")
    }

    KanteListView {
        id: rows
        objectName: "sceneRows"
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        model: rowKeys
        // A row scrolled away serves again: making one with strands costs more than filling it.
        reuseItems: true
        delegate: KanteListRow {
            id: row
            // A pooled row must not take the focus to the scene it shows next.
            ListView.onPooled: focus = false
            required property int index
            readonly property var modelData: list.items[index] ?? list.noItem
            readonly property bool section: modelData.kind === "section"
            readonly property var scene: modelData.scene ?? ({})
            objectName: section ? "section." + modelData.line : "scene." + scene.id
            width: ListView.view.rowWidth
            density: KanteListRow.Density.Compact
            opacity: section || scene.inBook ? 1 : KanteStyle.dimOpacity
            leadingText: section ? "" : scene.number
            leadingWidth: Kirigami.Units.gridUnit * 2
            text: section ? (modelData.text !== "" ? modelData.text : list.texts.t("scenelist.section"))
                          : (scene.heading !== "" ? scene.heading : list.texts.t("scene.notInBook"))
            readonly property var strands: scene.strands ?? []
            readonly property string stamp: scene.stamp ?? ""
            readonly property bool lined: !section && strands.length > 0
            readonly property string note: modelData.synopsis ? modelData.synopsis
                : (!section && !scene.inBook && scene.heading !== "" ? list.texts.t("scene.notInBook") : "")
            // Lines of the row's subtitle are kept empty for the strands, which lie on them, and
            // for a stamp that needs its own.
            subtitle: {
                if (!lined) {
                    return note
                }
                // A stacked row would wrap a long synopsis over many lines.
                const shown = stacked ? noteMetrics.elidedText(note, Qt.ElideRight, lineWidth) : note
                return (shown !== "" ? shown + "\n " : " ") + (stampOwnLine ? "\n " : "")
            }
            // Markers and length go under the texts when the strands would get too little room.
            minTextWidth: lined && strandLine ? strandLine.leastWidth : 0
            meta: section ? "" : list.marks(scene)
            property Item subtitleItem: null
            Component.onCompleted: subtitleItem = list.childNamed(row, "listRowSubtitle")

            // The heading has the room first: the stamp is cut, or goes to the strands' line.
            readonly property real stampRoom: {
                const gap = KanteStyle.unit(10)
                const length = scene.length ? figureMetrics.advanceWidth(scene.length) + Kirigami.Units.smallSpacing : 0
                const marks = meta !== "" ? figureMetrics.advanceWidth(meta) + gap : 0
                const indent = modelData.depth > 0 ? modelData.depth * Kirigami.Units.largeSpacing + gap : 0
                return width - KanteStyle.unit(24) - leadingWidth - gap - indent - marks - length - gap
                    - Math.ceil(headingMetrics.advanceWidth(text)) - KanteStyle.unit(2)
            }
            readonly property real stampFull: stamp !== "" ? list.stampWidth(stamp) : 0
            readonly property bool stampBelow: lined && stampFull > stampRoom
            // Beside the strands the stamp gets two fifths of their line at most; where that
            // leaves it or the first strand too little, it gets a line of its own.
            readonly property real lineWidth: subtitleItem ? subtitleItem.width : 0
            readonly property real sharedStamp: Math.min(stampFull, Math.floor(lineWidth * 0.4))
            readonly property bool stampOwnLine: stampBelow && strandLine !== null
                && (sharedStamp < Math.min(stampFull, KanteStyle.unit(40))
                    || strandLine.leastWidth + Kirigami.Units.smallSpacing + sharedStamp > lineWidth)
            property StampTag lowStamp: null
            readonly property bool stampCut: headStamp.item?.cut === true || lowStamp?.cut === true

            // The indent of the tree and a section's arrow.
            Row {
                Item {
                    width: modelData.depth * Kirigami.Units.largeSpacing
                    height: 1
                }
                // The terminal's marks: down open, right folded.
                Text {
                    id: arrow
                    objectName: "fold." + modelData.line
                    visible: row.section
                    width: Kirigami.Units.iconSizes.small
                    horizontalAlignment: Text.AlignHCenter
                    text: modelData.folded ? "\u25B8" : "\u25BE"
                    font: KanteStyle.defaultFont
                    color: KanteStyle.mutedTextColor
                    // Only a tap on the arrow folds; Enter on the row shows the heading.
                    TapHandler {
                        id: arrowTap
                        objectName: "arrowTap." + modelData.line
                        onTapped: {
                            list._arrowTapped = true
                            Qt.callLater(() => list._arrowTapped = false)
                            list.setFolded(modelData, !modelData.folded)
                        }
                    }
                }
            }
            // Its stamp, then its length on the page (DB-32), as in the terminal: `1 3/8`; a section's
            // the total of its scenes; pale while out of date.
            trailing: [
                Row {
                    spacing: Kirigami.Units.smallSpacing
                    Loader {
                        id: headStamp
                        anchors.verticalCenter: parent.verticalCenter
                        active: row.stamp !== "" && !row.stampBelow
                        visible: active
                        sourceComponent: StampTag {
                            objectName: "stamp." + row.scene.id
                            text: row.stamp
                            // Cut to the room left, down to a few letters.
                            width: Math.min(row.stampFull, Math.max(row.stampRoom, KanteStyle.unit(40)))
                        }
                    }
                    QQC2.Label {
                        objectName: "length." + (row.section ? "section." + modelData.line : row.scene.id)
                        readonly property string figure: row.section ? modelData.length : (row.scene.length ?? "")
                        visible: figure !== ""
                        anchors.verticalCenter: parent.verticalCenter
                        text: figure
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.monoFont(KanteStyle.labelFont().pointSize, false)
                        opacity: list.lengthsStale ? KanteStyle.dimOpacity : 1
                    }
                }
            ]
            // The second line: the strands, and the stamp where the first has no room for it.
            property StrandLine strandLine: null
            Loader {
                parent: row.subtitleItem
                active: row.lined && row.subtitleItem !== null
                width: parent ? parent.width : 0
                anchors.bottom: parent ? parent.bottom : undefined
                sourceComponent: Item {
                    implicitHeight: strandNames.implicitHeight * (row.stampOwnLine ? 2 : 1)
                    StrandLine {
                        id: strandNames
                        readonly property bool shared: below.active && !row.stampOwnLine
                        width: Math.max(0, parent.width - (shared ? row.sharedStamp + Kirigami.Units.smallSpacing : 0))
                        height: implicitHeight
                        strands: row.strands
                        Component.onCompleted: row.strandLine = strandNames
                    }
                    Loader {
                        id: below
                        x: row.stampOwnLine ? 0 : parent.width - width
                        y: row.stampOwnLine ? strandNames.height : 0
                        active: row.stampBelow
                        sourceComponent: StampTag {
                            id: lowTag
                            objectName: "stamp." + row.scene.id
                            text: row.stamp
                            width: row.stampOwnLine ? Math.min(row.stampFull, row.lineWidth) : row.sharedStamp
                            height: strandNames.height
                            Component.onCompleted: row.lowStamp = lowTag
                        }
                    }
                }
            }
            // The names a narrow row cannot show, or a cut stamp, on the mouse only. Made on the first hover: a tip per row would slow the scrolling.
            property bool hoveredOnce: false
            HoverHandler {
                id: rowHover
                parent: row
                onHoveredChanged: tipDue.start()
            }
            // Later: a handler added while Qt delivers the hover crashes it.
            Timer {
                id: tipDue
                interval: 0
                onTriggered: row.hoveredOnce = true
            }
            Loader {
                parent: row
                active: row.hoveredOnce && (row.stampCut
                    || (row.lined && row.strandLine !== null && !row.strandLine.complete))
                sourceComponent: KanteHoverTip {
                    objectName: "strandTip"
                    target: row
                    text: rowHover.hovered ? StrandData.tip(list.texts, row.strands, row.stamp) : ""
                }
            }
            // Only a scene the register knows has a sheet to put strands and a stamp on.
            readonly property bool markable: !section && scene.id !== ""
            TapHandler {
                objectName: "menuTap"
                // The row's default children go into its marker slot.
                parent: row
                enabled: row.markable
                acceptedButtons: Qt.RightButton
                onTapped: point => list.openMenu(row.scene, row, point.position.x, point.position.y)
            }
            Keys.onPressed: event => {
                const asked = event.key === Qt.Key_Menu
                    || (event.key === Qt.Key_F10 && (event.modifiers & Qt.ShiftModifier))
                if (asked && row.markable) {
                    event.accepted = true
                    list.openMenu(row.scene, row, row.leadingWidth, row.height)
                }
            }
            // A pressed row holds the focus back; only the click settles it on this row, a
            // press dragged off leaves it to the heir.
            onPressedChanged: {
                if (pressed) {
                    list.pressedRow = row
                    list.menuKey = list.keyOf(modelData)
                } else {
                    Qt.callLater(list.handOn)
                }
            }
            selected: !section && scene.id !== "" && scene.id === list.controller.sceneId
            Accessible.name: lined ? text + ", " + StrandData.listed(list.texts, strands) : text
            Accessible.description: section ? list.describeSection(modelData) : list.describe(scene)
            Keys.onDownPressed: event => list.arrowKeyed(event, modelData, index, 1)
            Keys.onUpPressed: event => list.arrowKeyed(event, modelData, index, -1)
            Keys.onLeftPressed: list.foldKeyed(modelData, index, "close")
            Keys.onRightPressed: list.foldKeyed(modelData, index, "open")
            onClicked: {
                // The focus is due to no other row, even if the menu this closes saw a change.
                list.focusHeir = ""
                // The tap on the arrow has folded; the rest of a section row shows its heading.
                if (list._arrowTapped) {
                    return
                }
                if (section) {
                    list.picked({ line: modelData.line })
                    return
                }
                if (scene.id !== "") {
                    list.controller.selectScene(scene.id)
                }
                list.picked(scene)
            }
        }
    }

    // Outside the layout's flow: it only holds popups.
    SceneMarkMenu {
        id: markMenu
        texts: list.texts
        controller: list.controller
        onBusyChanged: Qt.callLater(list.handOn)
    }
}
