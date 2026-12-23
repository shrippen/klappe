import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// D-78: the tables of a report, one under the other with their titles as the PDF has them. The
// cells are the file's, as the session hands them over (`controller.reportTables`); what a cell
// is sorted by (`keys`) and the scene of a row (`scenes`) come from the session too, nothing is
// worked out here. A long text wraps in its cell; a table wider than the view scrolls sideways.
//
//  Statistik                          <- title of the table
//  Figur     Szenen ▲ Repliken  …     <- head; a click sorts by it: up, down, as the file has it
//  ANNA      2        3         …     <- a click chooses the row, a double click or Enter goes to
//  BOB       2        2         …        its scene (`sceneRequested`), if it has one
//
//  Spielorte                          <- the next table
//
// The filter keeps the rows with the text in any cell, upper and lower case alike; a table with
// none is left out. The list holds a slot for each line and the delegates read the line they
// stand for (`slots` follows the count at its end), so a new sort or a new calculation changes
// what they show and keeps where they are, the focus on a head included.
ColumnLayout {
    id: block

    required property var texts
    /// `[{ title, head, rows, scenes, keys, shaded, foot }]`, as `controller.reportTables` has them.
    property var tables: []
    /// The rows keep what has this text in a cell.
    property string filter: ""
    /// Sorted tables: title of the table and its turn among tables of that title -> `{ column,
    /// descending }`; none for the order of the file. A table is named, not numbered by its place:
    /// a new scene before it does not move the sort.
    property var sorts: ({})
    /// The row chosen, as its table, scene, cells and turn among rows alike (`rowKeys`); empty for none. Kept over a sort
    /// and a new calculation while the row is there; else none is chosen.
    property string current: ""
    /// A row with a scene was opened (double click, Enter).
    signal sceneRequested(string id)

    /// Wide enough for the shortest column, narrow enough that two share a screen.
    readonly property real minColumn: Kirigami.Units.gridUnit * 3
    readonly property real maxColumn: Kirigami.Units.gridUnit * 28
    readonly property real gap: KanteStyle.unit(10)
    readonly property real pad: Kirigami.Units.smallSpacing
    readonly property real charWidth: metrics.averageCharacterWidth
    /// The lines of the list: a title, a head or a row each, in order (`flatten`).
    readonly property var lines: flatten(block.tables, block.sorts)
    readonly property string needle: filter.trim().toLowerCase()
    /// The widest table, which the sideways scroll takes.
    readonly property real tableWidth: lines.reduce((w, l) => Math.max(w, l.width), 0)

    spacing: 0

    FontMetrics {
        id: metrics
        font: KanteStyle.defaultFont
    }

    // The width of a column: its longest text, within the bounds.
    function widthOf(table, index) {
        let longest = String(table.head[index]).length
        for (const row of table.rows) {
            longest = Math.max(longest, String(row[index]).length)
        }
        return Math.min(maxColumn, Math.max(minColumn, longest * charWidth + 2 * pad))
    }

    // What the delegate of a line is built for: a head by the number of its columns (the header
    // keeps one item for each).
    function shapeOf(line) {
        return line.kind === "head" ? "head" + line.titles.length : line.kind
    }

    // One slot for each line: the list only changes at its end. A slot whose line has another
    // shape is made anew.
    property var shapes: []
    function fit() {
        const now = lines.map(shapeOf)
        for (let i = 0; i < Math.min(slots.count, now.length); i++) {
            if (shapes[i] !== now[i]) {
                slots.remove(i)
                slots.insert(i, { slot: i })
            }
        }
        shapes = now

        while (slots.count < lines.length) {
            slots.append({ slot: slots.count })
        }
        if (slots.count > lines.length) {
            slots.remove(lines.length, slots.count - lines.length)
        }
    }

    // A row that is gone is no longer chosen.
    onLinesChanged: {
        fit()
        if (current !== "" && !lines.some(l => l.key === current)) {
            current = ""
        }
    }
    Component.onCompleted: fit()

    ListModel {
        id: slots
    }

    // Moves the view by `dy` and keeps it inside the lines.
    function scrollBy(dy) {
        const top = list.originY
        const bottom = Math.max(top, top + list.contentHeight - list.height)

        list.contentY = Math.min(bottom, Math.max(top, list.contentY + dy))
    }

    // A head was clicked: the table is sorted by the column, then the other way, then as the
    // file has it.
    function cycleSort(table, column) {
        const next = Object.assign({}, sorts)
        const now = sorts[table]

        if (!now || now.column !== column) {
            next[table] = { column: column, descending: false }
        } else if (!now.descending) {
            next[table] = { column: column, descending: true }
        } else {
            delete next[table]
        }
        sorts = next
    }

    function matches(row) {
        return needle === "" || row.some(cell => String(cell).toLowerCase().includes(needle))
    }

    // The numbers of the rows of `table` that stay, in the order to show: sorted by the keys the
    // session made, rows alike in the order of the file. The last `foot` rows (a sum) stay at
    // the end of what is left. A table of such rows only (a legend) stays whatever the filter.
    function order(table, id, sortOf) {
        const end = table.rows.length - (table.foot || 0)
        const kept = []
        for (let i = 0; i < end; i++) {
            if (matches(table.rows[i])) {
                kept.push(i)
            }
        }
        const sort = sortOf[id]
        if (sort) {
            const sign = sort.descending ? -1 : 1
            const key = i => table.keys[i][sort.column]
            kept.sort((a, b) => {
                const by = key(a) < key(b) ? -1 : (key(a) > key(b) ? 1 : 0)
                return by * sign || a - b
            })
        }

        if (needle !== "" && kept.length === 0 && end > 0) {
            return kept
        }
        for (let i = end; i < table.rows.length; i++) {
            kept.push(i)
        }
        return kept
    }

    // What each row of `table` (named `id`) is: its table, its scene and its cells, and which
    // of the rows alike it is in the file, not its place.
    function rowKeys(table, id) {
        const seen = {}

        return table.rows.map((row, i) => {
            const base = [id, (table.scenes || [])[i] || ""].concat(row).join("\u001f")
            seen[base] = (seen[base] || 0) + 1

            return base + "\u001f" + seen[base]
        })
    }

    function flatten(list, sortOf) {
        const out = []
        let shown = 0
        const titles = {}
        for (const table of list) {
            // Tables of one title (scenes alike in the extract) are told apart by their turn.
            titles[table.title] = (titles[table.title] || 0) + 1
            const id = table.title + "\u001f" + titles[table.title]
            const keys = rowKeys(table, id)
            const rows = order(table, id, sortOf)
            // With a filter a table without a match is left out.
            if (needle !== "" && rows.length === 0) {
                continue
            }

            const widths = table.head.map((h, i) => widthOf(table, i))
            const width = widths.reduce((a, b) => a + b, 0) + Math.max(0, widths.length - 1) * gap
            const sort = sortOf[id]
            out.push({ kind: "title", text: table.title, width: width })
            out.push({ kind: "head", widths: widths, titles: table.head, width: width, table: id,
                       sorted: sort ? sort.column : -1, descending: sort ? sort.descending : false })
            for (const i of rows) {
                const shaded = (table.shaded || []).filter(s => s[0] === i).map(s => s[1])
                out.push({ kind: "row", widths: widths, cells: table.rows[i], width: width, shaded: shaded,
                           scene: (table.scenes || [])[i] || "", key: keys[i] })
            }
            shown += rows.length - (table.foot || 0)
        }

        // Nothing is left: one line says so.
        if (needle !== "" && shown === 0 && list.length > 0) {
            out.push({ kind: "none", width: 0 })
        }
        return out
    }

    // A new report: its own order, no row chosen.
    function reset() {
        sorts = ({})
        current = ""
    }

    // The row `key` is chosen.
    function choose(key) {
        current = key
        list.forceActiveFocus()
    }

    // Opens the scene of the row `line`; a row without one does nothing.
    function open(line) {
        if (line && line.scene !== "") {
            sceneRequested(line.scene)
        }
    }

    // The arrows move the chosen row one up or down, over the other tables' lines too.
    function stepRow(way) {
        const at = lines.findIndex(l => l.key === current)
        for (let i = at + way; i >= 0 && i < lines.length; i += way) {
            if (lines[i].kind !== "row") {
                continue
            }
            current = lines[i].key
            list.positionViewAtIndex(i, ListView.Contain)
            return
        }
    }

    // Space chooses the first row in view when none is.
    function chooseFirst() {
        const first = list.indexAt(0, list.contentY + 1)
        for (let i = Math.max(0, first); i < lines.length; i++) {
            if (lines[i].kind === "row") {
                current = lines[i].key
                return
            }
        }
    }

    Flickable {
        id: sideways
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        contentWidth: Math.max(width, block.tableWidth)
        contentHeight: height
        flickableDirection: Flickable.HorizontalFlick
        QQC2.ScrollBar.horizontal: QQC2.ScrollBar {}

        ListView {
            id: list
            objectName: "reportLines"
            width: sideways.contentWidth
            height: sideways.height
            clip: true
            model: slots
            QQC2.ScrollBar.vertical: QQC2.ScrollBar {}
            // Reached with Tab; the arrows scroll a line (or move the chosen row), Page up and
            // down a page, Home and End to the ends, Space chooses a row, Enter opens its
            // scene, Esc lets go of the row.
            activeFocusOnTab: true
            keyNavigationEnabled: false
            Accessible.role: Accessible.Table
            Accessible.name: block.tables.length > 0 ? block.tables[0].title : ""
            Keys.onPressed: event => {
                const chosen = block.lines.find(l => l.key === block.current)
                const moves = {}
                moves[Qt.Key_Up] = -1
                moves[Qt.Key_Down] = 1
                if (chosen && moves[event.key] !== undefined) {
                    block.stepRow(moves[event.key])
                    event.accepted = true
                    return
                }
                if (chosen && (event.key === Qt.Key_Return || event.key === Qt.Key_Enter)) {
                    block.open(chosen)
                    event.accepted = true
                    return
                }
                if (block.current !== "" && event.key === Qt.Key_Escape) {
                    block.current = ""
                    event.accepted = true
                    return
                }
                if (!chosen && event.key === Qt.Key_Space) {
                    block.chooseFirst()
                    event.accepted = true
                    return
                }

                const page = list.height * 0.9
                const steps = {}
                steps[Qt.Key_Up] = -KanteStyle.heightMedium
                steps[Qt.Key_Down] = KanteStyle.heightMedium
                steps[Qt.Key_PageUp] = -page
                steps[Qt.Key_PageDown] = page
                steps[Qt.Key_Home] = -list.contentHeight
                steps[Qt.Key_End] = list.contentHeight
                if (steps[event.key] === undefined) {
                    return
                }
                block.scrollBy(steps[event.key])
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

            delegate: Loader {
                id: line
                required property int index
                // The line this delegate stands for now; a new calculation or sort changes it
                // under the delegate, which keeps its place (and a focus in it).
                readonly property var datum: block.lines[index] || ({ kind: "" })
                width: ListView.view.width
                sourceComponent: ({ title: titleLine, head: headLine, row: rowLine, none: noneLine })[datum.kind]

                Component {
                    id: titleLine
                    KanteSectionLabel {
                        objectName: "reportTitle"
                        topPadding: Kirigami.Units.largeSpacing
                        text: line.datum.text
                        Accessible.role: Accessible.Heading
                    }
                }

                Component {
                    id: noneLine
                    QQC2.Label {
                        objectName: "reportNoMatch"
                        topPadding: Kirigami.Units.largeSpacing
                        color: KanteStyle.mutedTextColor
                        text: block.texts.t("report.viewNoMatch")
                    }
                }

                // The titles of a table; each is a button that sorts by its column (the page
                // owns the three steps), with the direction as an arrow.
                Component {
                    id: headLine
                    KanteTableHeader {
                        objectName: "reportHead"
                        sortable: true
                        columns: line.datum.titles.map((title, i) => ({ title: title, width: line.datum.widths[i] }))
                        sortColumn: line.datum.sorted
                        sortOrder: line.datum.descending ? Qt.DescendingOrder : Qt.AscendingOrder
                        ascendingText: block.texts.t("report.sortUp")
                        descendingText: block.texts.t("report.sortDown")
                        onSortRequested: column => block.cycleSort(line.datum.table, column)
                    }
                }

                Component {
                    id: rowLine
                    Item {
                        id: row
                        objectName: "reportRow"
                        readonly property bool chosen: line.datum.key === block.current
                        height: cells.height + 2 * block.pad

                        Row {
                            id: cells
                            y: block.pad
                            spacing: block.gap

                            Repeater {
                                model: line.datum.cells

                                QQC2.Label {
                                    id: cell
                                    required property int index
                                    required property string modelData
                                    // A blocked day (N-51) is grey; its sign is in the text.
                                    readonly property bool blocked: (line.datum.shaded || []).includes(index)
                                    readonly property string hint: blocked ? block.texts.t("report.blockedCell") : ""
                                    width: line.datum.widths[index]
                                    wrapMode: Text.Wrap
                                    color: KanteStyle.textColor
                                    text: modelData
                                    Accessible.description: hint
                                    background: Rectangle {
                                        objectName: "blockedCell"
                                        visible: cell.blocked
                                        color: KanteStyle.tint2Color
                                    }
                                    KanteHoverTip { text: cell.hint }
                                }
                            }
                        }
                        Rectangle {
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: parent.bottom
                            height: 1
                            color: KanteStyle.ruleColor
                        }
                        Rectangle {
                            anchors.fill: parent
                            visible: row.chosen
                            color: KanteStyle.selectionColor
                            z: -1
                        }
                        MouseArea {
                            anchors.fill: parent
                            onClicked: block.choose(line.datum.key)
                            onDoubleClicked: {
                                block.choose(line.datum.key)
                                block.open(line.datum)
                            }
                        }
                    }
                }
            }
        }
    }
}
