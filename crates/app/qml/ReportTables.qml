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
    /// `[{ title, head, rows, scenes, keys }]`, as `controller.reportTables` has them.
    property var tables: []
    /// The rows keep what has this text in a cell.
    property string filter: ""
    /// Sorted tables: title of the table -> `{ column, descending }`; none for the order of the file.
    /// The title names the table, not its place: a new scene before it moves it.
    property var sorts: ({})
    /// The row chosen, as its table, scene and cells (`rowKey`); empty for none. Kept over a sort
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
    // session made, rows alike in the order of the file.
    function order(table, sortOf) {
        const kept = []
        for (let i = 0; i < table.rows.length; i++) {
            if (matches(table.rows[i])) {
                kept.push(i)
            }
        }

        const sort = sortOf[table.title]
        if (!sort) {
            return kept
        }

        const sign = sort.descending ? -1 : 1
        const key = i => table.keys[i][sort.column]
        return kept.sort((a, b) => {
            const by = key(a) < key(b) ? -1 : (key(a) > key(b) ? 1 : 0)
            return by * sign || a - b
        })
    }

    // What the row `i` of `table` is: its table, its scene and its cells, not its place.
    function rowKey(table, i) {
        const scene = (table.scenes || [])[i] || ""

        return [table.title, scene].concat(table.rows[i]).join("\u001f")
    }

    function flatten(list, sortOf) {
        const out = []
        let shown = 0
        for (const table of list) {
            const rows = order(table, sortOf)
            // With a filter a table without a match is left out.
            if (needle !== "" && rows.length === 0) {
                continue
            }

            const widths = table.head.map((h, i) => widthOf(table, i))
            const width = widths.reduce((a, b) => a + b, 0) + Math.max(0, widths.length - 1) * gap
            const sort = sortOf[table.title]
            out.push({ kind: "title", text: table.title, width: width })
            out.push({ kind: "head", widths: widths, titles: table.head, width: width, table: table.title,
                       sorted: sort ? sort.column : -1, descending: sort ? sort.descending : false })
            for (const i of rows) {
                out.push({ kind: "row", widths: widths, cells: table.rows[i], width: width,
                           scene: (table.scenes || [])[i] || "", key: rowKey(table, i) })
            }
            shown += rows.length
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

                // The titles of a table; each is a button that sorts by its column, with the
                // direction as an arrow.
                Component {
                    id: headLine
                    Item {
                        id: head
                        objectName: "reportHead"
                        implicitHeight: header.implicitHeight

                        KanteTableHeader {
                            id: header
                            anchors.fill: parent
                            columns: line.datum.titles.map((title, i) => ({ title: title, width: line.datum.widths[i] }))
                        }

                        Repeater {
                            model: line.datum.titles.length

                            Item {
                                id: sorter
                                required property int index
                                readonly property bool sorted: line.datum.sorted === index
                                objectName: "sort." + index
                                x: header.columnX(index)
                                width: header.columnWidth(index)
                                height: head.height
                                activeFocusOnTab: true
                                Accessible.role: Accessible.Button
                                Accessible.name: block.texts.t("report.sortBy", { column: line.datum.titles[index] })
                                Accessible.description: !sorted ? "" : block.texts.t(line.datum.descending ? "report.sortDown" : "report.sortUp")
                                Accessible.onPressAction: block.cycleSort(line.datum.table, index)
                                Keys.onPressed: event => {
                                    const keys = [Qt.Key_Return, Qt.Key_Enter, Qt.Key_Space]
                                    if (!keys.includes(event.key)) {
                                        return
                                    }
                                    block.cycleSort(line.datum.table, index)
                                    event.accepted = true
                                }

                                Rectangle {
                                    anchors.fill: parent
                                    color: touch.containsMouse ? KanteStyle.tint1Color : "transparent"
                                }
                                KanteIcon {
                                    visible: sorter.sorted
                                    anchors.right: parent.right
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: Kirigami.Units.iconSizes.small
                                    height: width
                                    iconSource: line.datum.descending ? "arrow-down" : "arrow-up"
                                    color: KanteStyle.textColor
                                }
                                Rectangle {
                                    anchors.fill: parent
                                    visible: sorter.activeFocus
                                    color: "transparent"
                                    border.width: 2
                                    border.color: KanteStyle.focusColor
                                }
                                MouseArea {
                                    id: touch
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        sorter.forceActiveFocus()
                                        block.cycleSort(line.datum.table, sorter.index)
                                    }
                                }
                            }
                        }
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
                                    required property int index
                                    required property string modelData
                                    width: line.datum.widths[index]
                                    wrapMode: Text.Wrap
                                    color: KanteStyle.textColor
                                    text: modelData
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
