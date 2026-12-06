pragma ComponentBehavior: Bound
import QtQuick
import QtQml
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The shot list as a table (D-05, LH-71): the picture of the shot first (D-49), then the columns of the
// exported list (15), the short name and the setup, a row per shot in the order given, in shooting order a band per setup (LH-72). A click on a row
// selects the shot; double click or Enter edits the cell, Enter or a click away sends it, Esc
// drops it. The number is a chip in the colour of the shot's camera, whose label has its own
// column (LH-111); with `descriptionOpen` the selected shot's long description is a second line
// under its row (LH-112). Size, rig and figures are chips (D-49); a size chip gives way to the editor.
//
//  Bild  Nr.  Kam. Obj.  Größe     Gerät     Figuren  …     Up/Down: row, Left/Right: column
//  ── Setup 1 ───────────────────────────────────────     Enter or F2: edit the cell
//  [▮]   12.1  A   35    [Totale]  [Dolly]   [Ilva]
FocusScope {
    id: table

    /// How a column is edited: text as typed, one of a list, or not at all (computed).
    enum Kind {
        Text,
        Choice,
        Fixed
    }

    required property var texts
    /// The rows (`ShotRow`s with `lens_label`), already in the order to show.
    property var shots: []
    property string selectedId: ""
    /// "shooting" puts a band with the setup in front of each group.
    property string order: "cut"
    /// The selected shot shows its description as a second line (LH-112).
    property bool descriptionOpen: false
    /// Choices of the Choice columns, as in the shot form.
    property var cameras: []
    property var sizes: []
    property var angles: []
    property var movements: []
    // `shotImage` and `editRevision`: the picture column shows a shot's camera view without
    // a storyboard picture, as the tiles do. Without it the column shows the pictures only.
    property var controller: null
    // The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    signal picked(string id)
    /// Ctrl+Enter on a row: the shot's fields are asked for (D-71); every other key stays in the table.
    signal openRequested(string id)
    /// A cell was edited: the column's key is the field `editShot` names.
    signal edited(string id, string field, string value)

    // The shot and column in the editor; no id: no editor.
    property string editId: ""
    property int editColumn: 0
    property int currentColumn: 1
    // Counts refused values; the cells' texts read it, so an editor goes back to the model.
    property int refused: 0

    readonly property real rowHeight: KanteStyle.heightMedium
    readonly property real _unit: Kirigami.Units.gridUnit

    // Picture, number and the chips first: they are what a narrow column shows before it scrolls (D-49).
    readonly property var _specs: [
        { key: "image", kind: ShotTable.Kind.Fixed, title: "field.image", width: _unit * 6 },
        { key: "number", kind: ShotTable.Kind.Text, title: "field.number", width: _unit * 4 },
        { key: "size", kind: ShotTable.Kind.Choice, title: "field.size", width: _unit * 8 },
        { key: "rig", kind: ShotTable.Kind.Fixed, title: "field.rig", width: _unit * 6 },
        { key: "figures", kind: ShotTable.Kind.Fixed, title: "field.figures", width: _unit * 12 },
        { key: "camera", kind: ShotTable.Kind.Choice, title: "field.camera", width: _unit * 5 },
        { key: "lens", kind: ShotTable.Kind.Text, title: "field.lens", width: _unit * 5 },
        { key: "setup", kind: ShotTable.Kind.Fixed, title: "field.setup", width: _unit * 4 },
        { key: "short_name", kind: ShotTable.Kind.Text, title: "field.shortName", width: _unit * 8 },
        { key: "angle", kind: ShotTable.Kind.Choice, title: "field.perspective", width: _unit * 8 },
        { key: "movement", kind: ShotTable.Kind.Choice, title: "field.movement", width: _unit * 8 },
        { key: "from_s", kind: ShotTable.Kind.Fixed, title: "field.from", width: _unit * 4 },
        { key: "to_s", kind: ShotTable.Kind.Fixed, title: "field.to", width: _unit * 4 },
        { key: "duration", kind: ShotTable.Kind.Fixed, title: "field.duration", width: _unit * 4 },
        { key: "description", kind: ShotTable.Kind.Text, title: "field.description", width: _unit * 16 },
        { key: "props", kind: ShotTable.Kind.Text, title: "field.props", width: _unit * 10 },
        { key: "gear", kind: ShotTable.Kind.Text, title: "field.gear", width: _unit * 10 },
        { key: "crew", kind: ShotTable.Kind.Text, title: "field.crew", width: _unit * 10 },
        { key: "note", kind: ShotTable.Kind.Text, title: "field.note", width: _unit * 12 },
        { key: "axis_against", kind: ShotTable.Kind.Fixed, title: "field.axisAgainst", width: _unit * 8 }
    ]

    // The columns whose cell is a picture or chips, not text.
    readonly property var _drawn: ["number", "image", "size", "rig", "figures"]

    // Each title's width in the header's font, so no title is cut (e.g. "BRENNWEITE (MM)").
    readonly property var _titleWidths: {
        const out = []
        for (let i = 0; i < titleSizes.count; i++) {
            out.push(titleSizes.objectAt(i).advanceWidth)
        }
        return out
    }
    readonly property var columns: _specs.map((c, i) => Object.assign({}, c, {
        width: Math.max(c.width, Math.ceil(_titleWidths[i] || 0))
    }))

    // The camera views of the picture column, made one per tick (NF-05).
    ViewTicker {
        id: viewTicker
        controller: table.controller
        shown: table.visible
    }
    readonly property int interval: viewTicker.interval

    Instantiator {
        id: titleSizes
        model: table._specs
        TextMetrics {
            required property var modelData
            font: KanteStyle.labelFont()
            text: table.texts.t(modelData.title)
        }
    }

    readonly property var planKeys: [Qt.Key_F2, Qt.Key_Return, Qt.Key_Enter, Qt.Key_Delete, Qt.Key_R, Qt.Key_G]

    // The rows plus a band before each new setup in shooting order.
    readonly property var items: {
        const out = []
        let setup = 0
        for (const shot of shots) {
            if (order === "shooting" && shot.setup !== setup) {
                setup = shot.setup
                out.push({ band: true, setup: setup })
            }
            out.push({ band: false, shot: shot })
        }
        return out
    }

    // Row and column of the shot with `id` in `items`; -1 if it is not listed.
    function rowOf(id) {
        return items.findIndex(i => !i.band && i.shot.id === id)
    }

    // What the cell of `shot` shows.
    function cellText(shot, key) {
        switch (key) {
        case "camera": return shot.camera_label
        case "lens": return shot.lens_label
        case "size": return texts.t("size." + shot.size)
        case "angle": return texts.t("angle." + shot.angle)
        case "movement": return texts.t("movement." + shot.movement)
        case "from_s": return texts.num(shot.from_s, 1)
        case "to_s": return texts.num(shot.to_s, 1)
        case "duration": return texts.num(shot.to_s - shot.from_s, 1)
        case "setup": return String(shot.setup)
        case "rig": return shot.rig ? texts.t("rig." + shot.rig) : ""
        default: return shot[key]
        }
    }

    // What a text editor starts with: the lens only if the shot has its own.
    function editText(shot, key) {
        if (key === "lens") {
            return shot.own_lens_mm !== null ? texts.num(shot.own_lens_mm, 1) : ""
        }
        return shot[key]
    }

    // The values of a Choice column, and the one the shot has now.
    function choicesOf(key) {
        switch (key) {
        case "camera": return { ids: cameras.map(c => c.id), names: cameras.map(c => c.name) }
        case "size": return { ids: sizes, names: sizes.map(s => texts.t("size." + s)) }
        case "angle": return { ids: angles, names: angles.map(a => texts.t("angle." + a)) }
        default: return { ids: movements, names: movements.map(m => texts.t("movement." + m)) }
        }
    }
    function choiceNow(shot, key) {
        return key === "camera" ? shot.camera : shot[key]
    }

    // The three parts of a choice cell's editor, for the search field and the combo box alike.
    function choiceNames(shot, key) {
        return shot ? choicesOf(key).names : []
    }
    function choiceIndex(shot, key) {
        return shot ? choicesOf(key).ids.indexOf(choiceNow(shot, key)) : -1
    }
    function pickChoice(shot, key, index) {
        commit(shot, key, choicesOf(key).ids[index], choiceNow(shot, key))
    }

    // Whether the cell can be edited: not the computed columns, nor a lens the marks give.
    function editable(shot, column) {
        const col = columns[column]
        if (col.kind === ShotTable.Kind.Fixed) {
            return false
        }
        // A version has the camera of its base (LH-76).
        if (col.key === "camera" && shot.is_version) {
            return false
        }
        return !(col.key === "lens" && shot.lens_from_marks)
    }

    function edit(id, column) {
        const row = rowOf(id)
        if (row < 0 || !editable(items[row].shot, column)) {
            return
        }
        picked(id)
        currentColumn = column
        editColumn = column
        editId = id
    }

    /// The rows take the keyboard (the panel gives it back after the fields were shown).
    function focusRows() {
        list.forceActiveFocus()
    }

    // Enter edits the cell, Ctrl+Enter asks for the shot's fields.
    function enter(event) {
        if (event.modifiers & Qt.ControlModifier) {
            openRequested(selectedId)
            return
        }
        edit(selectedId, currentColumn)
    }

    function stopEdit() {
        editId = ""
        list.forceActiveFocus()
    }

    // Sends the cell's value unless it is what it was.
    function commit(shot, key, value, was) {
        stopEdit()
        if (value === was) {
            return
        }
        edited(shot.id, key, value)
    }

    // Moves the selection to the next or previous shot (bands are skipped).
    function step(delta) {
        let row = rowOf(selectedId)
        const next = row < 0 ? 0 : row + delta
        for (row = next; row >= 0 && row < items.length; row += delta) {
            if (!items[row].band) {
                picked(items[row].shot.id)
                return
            }
        }
    }

    implicitHeight: rowHeight * 6

    Flickable {
        id: sideways
        anchors.fill: parent
        clip: true
        contentWidth: Math.max(width, head.implicitWidth)
        contentHeight: height
        boundsBehavior: Flickable.StopAtBounds
        flickableDirection: Flickable.HorizontalFlick
        QQC2.ScrollBar.horizontal: QQC2.ScrollBar {}

        KanteTableHeader {
            id: head
            objectName: "shotHead"
            width: sideways.contentWidth
            implicitWidth: table.columns.reduce((sum, c) => sum + c.width, 0) + (table.columns.length - 1) * spacing
            columns: table.columns.map(c => ({ title: table.texts.t(c.title), width: c.width }))
        }

        ListView {
            id: list
            objectName: "shotRows"
            anchors.top: head.bottom
            anchors.bottom: parent.bottom
            width: sideways.contentWidth
            clip: true
            focus: true
            model: table.items
            currentIndex: table.rowOf(table.selectedId)
            QQC2.ScrollBar.vertical: rowsBar

            onCurrentIndexChanged: positionViewAtIndex(currentIndex, ListView.Contain)

            Keys.onUpPressed: table.step(-1)
            Keys.onDownPressed: table.step(1)
            Keys.onLeftPressed: table.currentColumn = Math.max(0, table.currentColumn - 1)
            Keys.onRightPressed: table.currentColumn = Math.min(table.columns.length - 1, table.currentColumn + 1)
            Keys.onReturnPressed: event => table.enter(event)
            Keys.onEnterPressed: event => table.enter(event)
            // The plan's window shortcuts (F2, Enter, Delete, R, G, Ctrl+D) are not for a row.
            Keys.onShortcutOverride: event => {
                const duplicate = event.key === Qt.Key_D && (event.modifiers & Qt.ControlModifier)
                event.accepted = table.planKeys.indexOf(event.key) >= 0 || duplicate
            }
            Keys.onPressed: event => {
                if (event.key !== Qt.Key_F2) {
                    return
                }
                table.edit(table.selectedId, table.currentColumn)
                event.accepted = true
            }

            delegate: Item {
                id: line
                required property int index
                required property var modelData
                readonly property bool band: modelData.band
                readonly property var shot: modelData.shot
                readonly property bool selected: !band && shot.id === table.selectedId

                width: list.width
                height: band ? table.rowHeight * 0.75 : table.rowHeight * (selected && table.descriptionOpen ? 2 : 1)

                Rectangle {
                    objectName: line.band ? "" : "rowFill-" + line.shot.id
                    anchors.fill: parent
                    color: line.selected ? KanteStyle.selectionColor : "transparent"
                }
                Rectangle {
                    objectName: line.band ? "" : "rowEdge-" + line.shot.id
                    visible: line.selected
                    width: KanteStyle.edgeWidth
                    height: parent.height
                    color: KanteStyle.focusColor
                }
                Rectangle {
                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: KanteStyle.borderWidth
                    color: KanteStyle.ruleColor
                }

                // Setup band (shooting order).
                QQC2.Label {
                    objectName: "setupBand"
                    visible: line.band
                    anchors.verticalCenter: parent.verticalCenter
                    x: Kirigami.Units.smallSpacing
                    color: KanteStyle.mutedTextColor
                    font: KanteStyle.labelFont()
                    text: line.band ? table.texts.t("field.setup") + " " + line.modelData.setup : ""
                }

                // The long description of the selected shot (LH-112).
                QQC2.Label {
                    objectName: "descriptionLine"
                    visible: line.selected && table.descriptionOpen
                    x: Kirigami.Units.smallSpacing
                    y: table.rowHeight
                    width: parent.width - 2 * Kirigami.Units.smallSpacing
                    height: table.rowHeight
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    color: !line.band && line.shot.description ? KanteStyle.textColor : KanteStyle.mutedTextColor
                    text: line.band ? "" : (line.shot.description || table.texts.t("field.description"))
                }

                TapHandler {
                    enabled: !line.band
                    onTapped: {
                        list.forceActiveFocus()
                        table.picked(line.shot.id)
                    }
                }

                Repeater {
                    model: line.band ? 0 : table.columns.length

                    delegate: Item {
                        id: cell
                        required property int index
                        readonly property var col: table.columns[index]
                        readonly property bool editing: table.editId === line.shot.id && table.editColumn === index
                        x: head.columnX(index)
                        width: head.columnWidth(index)
                        height: table.rowHeight

                        // The current cell of the selected row: a frame.
                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: KanteStyle.borderWidth
                            visible: line.selected && table.currentColumn === cell.index && list.activeFocus
                            color: "transparent"
                            border.width: KanteStyle.borderWidth
                            border.color: KanteStyle.focusColor
                        }

                        // The number in its camera's colour; the camera's label is its own column.
                        KanteChip {
                            objectName: "numberChip-" + line.shot.id
                            visible: cell.col.key === "number" && !cell.editing
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            interactive: false
                            chipColor: line.shot.camera_color ? KanteStyle.labelColor(line.shot.camera_color) : KanteStyle.textColor
                            text: { table.refused; return line.shot.number }
                        }

                        // The storyboard picture (LH-74) or the camera's view, small; only in
                        // its column, so no other cell loads the picture.
                        Loader {
                            active: cell.col.key === "image"
                            anchors.fill: parent
                            anchors.margins: KanteStyle.borderWidth * 2
                            sourceComponent: ShotThumb {
                                objectName: "shotThumb-" + line.shot.id
                                shotId: line.shot.id
                                source: line.shot.image_url ? line.shot.image_url : ""
                                aspect: line.shot.aspect
                                surfaceSource: table.surfaceSource
                                ticker: viewTicker
                                inView: table.visible && line.y + line.height > list.contentY && line.y < list.contentY + list.height
                            }
                        }

                        // Size and rig: one chip, the text of the cell.
                        KanteChip {
                            objectName: "chip-" + cell.col.key + "-" + line.shot.id
                            visible: (cell.col.key === "size" && !cell.editing) || (cell.col.key === "rig" && !!line.shot.rig)
                            anchors.verticalCenter: parent.verticalCenter
                            width: Math.min(parent.width, implicitWidth)
                            interactive: false
                            text: { table.refused; return visible ? table.cellText(line.shot, cell.col.key) : "" }
                        }

                        // The figures in the camera's frame, a chip each in the figure's colour; the
                        // whole chips that fit, then "+n" for the rest.
                        Row {
                            id: figures
                            objectName: cell.col.key === "figures" ? "figureChips-" + line.shot.id : ""
                            visible: cell.col.key === "figures"
                            anchors.verticalCenter: parent.verticalCenter
                            width: parent.width
                            spacing: Kirigami.Units.smallSpacing

                            readonly property var names: cell.col.key === "figures" ? line.shot.figures : []
                            // How many chips fit beside the "+n" chip that stands for the others.
                            property int fit: names.length

                            function measure() {
                                let used = 0
                                let n = 0
                                for (; n < names.length; n++) {
                                    const chip = chips.itemAt(n)
                                    if (!chip) {
                                        return
                                    }
                                    used += chip.implicitWidth + spacing
                                    if (used - spacing > width) {
                                        break
                                    }
                                }
                                if (n < names.length) {
                                    // Make room for "+n": drop chips until it fits too.
                                    const room = width - more.implicitWidth - spacing
                                    let w = 0
                                    let k = 0
                                    while (k < n && w + chips.itemAt(k).implicitWidth <= room) {
                                        w += chips.itemAt(k).implicitWidth + spacing
                                        k++
                                    }
                                    n = k
                                }
                                fit = n
                            }

                            onWidthChanged: measure()

                            Repeater {
                                id: chips
                                model: figures.names
                                delegate: KanteChip {
                                    required property var modelData
                                    required property int index
                                    visible: index < figures.fit
                                    interactive: false
                                    chipColor: KanteStyle.labelColor(modelData.color)
                                    text: modelData.name
                                }
                                onItemAdded: figures.measure()
                            }
                            KanteChip {
                                id: more
                                objectName: "moreFigures"
                                visible: figures.fit < figures.names.length
                                interactive: false
                                text: "+" + (figures.names.length - figures.fit)
                                toolTip: figures.names.slice(figures.fit).map(f => f.name).join(", ")
                            }
                        }

                        QQC2.Label {
                            objectName: "cell-" + cell.col.key
                            visible: !cell.editing && table._drawn.indexOf(cell.col.key) < 0
                            anchors.fill: parent
                            verticalAlignment: Text.AlignVCenter
                            elide: Text.ElideRight
                            color: cell.col.kind === ShotTable.Kind.Fixed ? KanteStyle.mutedTextColor : KanteStyle.textColor
                            text: { table.refused; return table.cellText(line.shot, cell.col.key) }
                        }

                        // A click makes the cell current, a double click edits it.
                        function open() {
                            table.currentColumn = index
                            table.edit(line.shot.id, index)
                        }

                        TapHandler {
                            acceptedButtons: Qt.LeftButton
                            onDoubleTapped: cell.open()
                            onTapped: table.currentColumn = cell.index
                        }

                        Loader {
                            anchors.fill: parent
                            active: cell.editing
                            sourceComponent: cell.col.kind !== ShotTable.Kind.Choice ? textEditor
                                : (cell.col.key === "camera" ? cameraEditor : choiceEditor)
                            onLoaded: item.start(line.shot, cell.col)
                        }
                    }
                }
            }
        }
    }

    // The rows' bar sits at the table's right edge, not the list's: the list is as wide as all
    // columns and scrolls sideways under it.
    QQC2.ScrollBar {
        id: rowsBar
        objectName: "shotRowsBar"
        orientation: Qt.Vertical
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.topMargin: head.height
        anchors.bottom: parent.bottom
    }

    Component {
        id: textEditor

        KanteTextField {
            id: field
            objectName: "cellEditor"
            property var shot: null
            property string key: ""
            property bool dropped: false

            function start(row, col) {
                shot = row
                key = col.key
                text = table.editText(row, col.key)
                forceActiveFocus()
                selectAll()
            }

            inputMethodHints: key === "lens" ? Qt.ImhFormattedNumbersOnly : Qt.ImhNone
            Keys.onEscapePressed: {
                dropped = true
                table.stopEdit()
            }
            onEditingFinished: {
                if (dropped || !shot) {
                    return
                }
                table.commit(shot, key, text, table.editText(shot, key))
            }
        }
    }

    // The cameras grow with the project: typing narrows them.
    Component {
        id: cameraEditor

        KanteSearchCombo {
            id: search
            objectName: "cellEditor"
            property var shot: null
            property string key: ""

            function start(row, col) {
                shot = row
                key = col.key
                forceActiveFocus()
                openList()
            }

            model: table.choiceNames(shot, key)
            currentIndex: table.choiceIndex(shot, key)
            onActivated: index => table.pickChoice(shot, key, index)
            // Picked, dismissed or left: the edit ends, after a pick has been sent.
            onPopupOpenChanged: {
                if (!popupOpen) {
                    Qt.callLater(table.stopEdit)
                }
            }
        }
    }

    Component {
        id: choiceEditor

        KanteComboBox {
            id: box
            objectName: "cellEditor"
            property var shot: null
            property string key: ""

            function start(row, col) {
                shot = row
                key = col.key
                forceActiveFocus()
                popup.open()
            }

            model: table.choiceNames(shot, key)
            currentIndex: table.choiceIndex(shot, key)
            onActivated: index => table.pickChoice(shot, key, index)

            Connections {
                target: box.popup
                function onClosed() {
                    table.stopEdit()
                }
            }
        }
    }
}
