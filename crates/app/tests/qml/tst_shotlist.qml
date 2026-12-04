import QtQuick
import QtQuick.Controls as QQC2
import QtCore
import QtTest
import Kante
import "../../qml"

// The shot area's list (D-05, LH-70, LH-72): tiles and table, the switches between them, the
// selection and the edit in a cell. Each view also leaves a picture in the temp folder (TMPDIR).
TestCase {
    id: tc
    name: "ShotList"
    width: 480
    height: 760
    visible: true
    when: windowShown

    // Cut order 12.1 (A, setup 1), 12.2 (B, setup 2), 12.3 (A, setup 1); shooting order groups the setups.
    readonly property var rows: [
        row("s1", "12.1", "a", "A", "wide", "static", 35, 2.39, 1, 0, 6),
        row("s2", "12.2", "b", "B", "close-up", "dolly", 85, 1.78, 2, 6, 12, true),
        row("s3", "12.3", "a", "A", "medium", "pan", 35, 2.39, 1, 12, 20)
    ]

    function row(id, number, camera, label, size, movement, lens, aspect, setup, from, to, jump) {
        return {
            id: id, number: number, camera: camera, camera_label: label, aspect: aspect, follows: "",
            size: size, angle: "eye-level", movement: movement, movement_hint: "", lens_mm: lens,
            lens_to_mm: null, lens_from_marks: false, own_lens_mm: null, from_s: from, to_s: to,
            short_name: "Kurz " + number, camera_color: camera === "a" ? "red" : "orange", image: "", image_url: "",
            description: "Szene " + number, props: "", gear: "", crew: "", note: "", axis_jump: jump === true, axis_against: jump === true ? "12.1, 12.3" : "", setup: setup,
            rig: movement === "dolly" ? "dolly" : "", figures: size === "wide" ? [] : [{ name: "Ilva", color: "purple" }, { name: "Wärter", color: "orange" }]
        }
    }

    QtObject {
        id: fake
        property string tracksJson: JSON.stringify([
            { kind: "camera", id: "a", name: "A" },
            { kind: "camera", id: "b", name: "B" }
        ])
        property string choicesJson: JSON.stringify({ size: ["extreme-wide", "wide", "medium-wide", "cowboy", "medium", "medium-close", "close-up", "extreme-close-up"], angle: ["eye-level", "high", "low", "birds-eye", "worms-eye", "dutch"], movement: ["static", "pan", "dolly"] })
        property string shotsJson: JSON.stringify(tc.rows)
        property string shotsShootingJson: JSON.stringify([tc.rows[0], tc.rows[2], tc.rows[1]])
        property bool loaded: true
        property bool accept: true
        property var calls: []
        property var selects: []

        function canAddShot() { return true }
        function addShotNamed(shortName, description) { return true }
        function copyShot() { return true }
        function deleteShot() { return true }
        function setupChoices() { return "[]" }
        function setFollow() { return true }
        function selectShot(id) { selects.push(id) }
        function editShot(id, field, value) {
            calls.push([id, field, value])
            return accept
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: panelComponent
        ShotPanel {
            width: 480
            height: 760
            texts: de
            controller: fake
        }
    }

    function make(view, order, selected) {
        fake.calls = []
        fake.selects = []
        fake.accept = true
        const panel = createTemporaryObject(panelComponent, tc, {
            view: view, order: order || "cut", shot: selected ? rows.find(r => r.id === selected) : null
        })
        verify(panel)
        return panel
    }

    function part(panel, name) {
        const item = findChild(panel, name)
        verify(item, name)
        return item
    }

    function shoot(panel, name) {
        const dir = StandardPaths.writableLocation(StandardPaths.TempLocation).toString().replace("file://", "")
        grabImage(panel).save(dir + "/klappe-shots-" + name + ".png")
    }

    // The index of the column with `key`.
    function col(table, key) {
        return table.columns.findIndex(c => c.key === key)
    }

    function numbers(table) {
        return table.items.filter(i => !i.band).map(i => i.shot.number)
    }

    // Typing keeps the text binding alive, unlike `field.text = ...`.
    function type(field, text) {
        field.remove(0, field.length)
        field.insert(0, text)
    }

    function test_the_switch_chooses_the_view() {
        const panel = make("tiles")
        const picked = createTemporaryObject(spyComponent, tc, { target: panel, signalName: "viewPicked" })
        verify(part(panel, "shotTiles").visible)
        verify(!part(panel, "shotTable").visible)

        part(panel, "viewSwitch").select(1)

        compare(picked.count, 1)
        compare(picked.signalArguments[0][0], "table")
        panel.view = "table"
        verify(!part(panel, "shotTiles").visible)
        verify(part(panel, "shotTable").visible)
        compare(part(panel, "viewSwitch").currentIndex, 1)
    }

    Component {
        id: spyComponent
        SignalSpy {}
    }

    function test_the_switch_chooses_the_order() {
        const panel = make("table")
        const picked = createTemporaryObject(spyComponent, tc, { target: panel, signalName: "orderPicked" })

        part(panel, "orderSwitch").select(1)

        compare(picked.count, 1)
        compare(picked.signalArguments[0][0], "shooting")
    }

    function test_the_switch_is_labelled_in_both_languages() {
        compare(part(make("tiles"), "viewSwitch").model, ["Kacheln", "Tabelle"])

        const panel = createTemporaryObject(panelComponent, tc, { texts: en })

        compare(part(panel, "viewSwitch").model, ["Tiles", "Table"])
        compare(part(panel, "orderSwitch").model, ["Cut order", "Shooting order"])
    }

    function test_a_tile_has_the_frame_of_its_camera() {
        const panel = make("tiles")

        compare(part(panel, "tile-s1").stageAspect, 2.39)
        compare(part(panel, "tile-s2").stageAspect, 1.78)
        compare(part(panel, "tile-s1").name, "A · Totale")
        compare(part(panel, "tile-s2").figure, "85 mm")
    }

    // The jump is a sign and a word on the tile, not only the tier colour.
    function test_a_tile_names_an_axis_jump() {
        const panel = make("tiles")
        const jump = part(panel, "axisJump-s2")

        verify(jump.visible)
        compare(jump.text, "Achsensprung")
        compare(jump.iconName, "dialog-warning")
        verify(!part(panel, "axisJump-s1").visible)
    }

    function test_a_tile_click_selects_the_shot() {
        const panel = make("tiles", "cut", "s3")

        verify(part(panel, "tile-s3").selected)
        verify(!part(panel, "tile-s1").selected)

        part(panel, "tile-s2").clicked()

        compare(fake.selects, ["s2"])
    }

    function test_tiles_follow_the_order() {
        const panel = make("tiles", "shooting", "s3")

        compare(part(panel, "shotTiles").shots.map(s => s.number), ["12.1", "12.3", "12.2"])
        shoot(panel, "tiles")
    }

    function test_the_table_lists_the_cut_order() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        compare(numbers(table), ["12.1", "12.2", "12.3"])
        verify(!table.items.some(i => i.band))
        shoot(panel, "table-cut")
    }

    function test_the_shooting_order_groups_the_setups() {
        const panel = make("table", "shooting", "s3")
        const table = part(panel, "shotTable")
        shoot(panel, "table-shooting")

        compare(table.items.map(i => i.band ? "setup " + i.setup : i.shot.number),
                ["setup 1", "12.1", "12.3", "setup 2", "12.2"])
    }

    function test_the_table_has_the_columns_of_the_export() {
        const table = part(make("table"), "shotTable")

        compare(table.columns.map(c => de.t(c.title)), ["Storyboard-Bild", "Nummer", "Größe", "Gerät", "Figuren", "Kamera", "Brennweite (mm)", "Setup",
            "Kurzname", "Perspektive", "Bewegung", "Von (s)", "Bis (s)", "Dauer (s)", "Beschreibung", "Requisiten", "Technik", "Team",
            "Notiz", "Achsensprung gegen"])
        compare(table.cellText(tc.rows[1], "camera"), "B")
        compare(table.cellText(tc.rows[1], "size"), "Groß")
        compare(table.cellText(tc.rows[1], "duration"), "6")
        compare(table.cellText(tc.rows[1], "setup"), "2")
    }

    // A header cut short ("BRENNWEITE…") hides the unit; each title must fit its column. The
    // app runs the Kante style, whose labels are wider capitals.
    function test_no_column_header_is_cut() {
        KanteStyle.kind = KanteStyle.Kind.Kante
        const cut = []
        for (const lang of [de, en]) {
            const panel = createTemporaryObject(panelComponent, tc, { texts: lang, view: "table" })
            const table = part(panel, "shotTable")
            const titles = part(panel, "shotHead").children.filter(c => c.Accessible.role === Accessible.ColumnHeader)

            compare(titles.length, table.columns.length)
            for (const title of titles) {
                if (title.truncated) {
                    cut.push(lang.language + " " + title.text + ": " + Math.ceil(title.contentWidth) + " of " + Math.floor(title.width) + " px")
                }
            }
        }
        KanteStyle.kind = KanteStyle.Kind.System
        compare(cut, [])
    }

    // The jump column names the opposing shots, as the export does; it is computed, so read only.
    function test_the_axis_column_names_the_opposing_shots() {
        const table = part(make("table"), "shotTable")
        const column = table.columns.findIndex(c => c.key === "axis_against")

        compare(table.cellText(tc.rows[1], "axis_against"), "12.1, 12.3")
        compare(table.cellText(tc.rows[0], "axis_against"), "")
        verify(!table.editable(tc.rows[1], column))
    }

    // A version has the camera of its base (LH-76): its camera cell is read only.
    function test_the_camera_cell_of_a_version_is_read_only() {
        const table = part(make("table"), "shotTable")
        const column = table.columns.findIndex(c => c.key === "camera")

        verify(table.editable(tc.rows[0], column))
        verify(!table.editable(Object.assign({}, tc.rows[0], { is_version: true }), column))
    }

    // The selected row wears Kante's selection role and edge, as `KanteListRow`.
    function test_the_selected_row_has_the_kante_selection() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")
        const fill = findChild(table, "rowFill-s2")
        const edge = findChild(table, "rowEdge-s2")

        verify(fill)
        compare(fill.color, KanteStyle.selectionColor)
        compare(edge.width, KanteStyle.edgeWidth)
        verify(!findChild(table, "rowEdge-s1").visible)
    }

    // The number is a chip in its camera's colour, the short name has a column (LH-111).
    function test_the_number_wears_the_colour_of_its_camera() {
        const panel = make("table", "cut", "s2")
        waitForRendering(part(panel, "shotRows"))

        const chip = part(panel, "numberChip-s2")
        compare(chip.text, "12.2")
        compare(chip.chipColor, KanteStyle.labelColor("orange"))
        compare(part(panel, "numberChip-s1").chipColor, KanteStyle.labelColor("red"))
        compare(part(panel, "shotTable").cellText(tc.rows[1], "camera"), "B")
        compare(part(panel, "shotTable").cellText(tc.rows[1], "short_name"), "Kurz 12.2")
    }

    function test_the_tile_has_a_chip_with_number_and_short_name() {
        const panel = make("tiles")

        compare(part(panel, "numberChip-s1").text, "12.1")
        compare(part(panel, "numberChip-s1").chipColor, KanteStyle.labelColor("red"))
        compare(part(panel, "shortName-s2").text, "Kurz 12.2")
    }

    // LH-112: the selected shot's description is a second line under its row.
    function test_the_description_opens_a_second_line() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")
        const list = part(panel, "shotRows")
        waitForRendering(list)

        compare(list.itemAtIndex(1).height, table.rowHeight)
        panel.descriptionOpen = true

        compare(list.itemAtIndex(1).height, table.rowHeight * 2)
        compare(list.itemAtIndex(0).height, table.rowHeight)
        const line = findChild(list.itemAtIndex(1), "descriptionLine")
        verify(line.visible)
        compare(line.text, "Szene 12.2")
        verify(!findChild(list.itemAtIndex(0), "descriptionLine").visible)
    }

    function test_a_click_on_a_row_selects_the_shot() {
        const panel = make("table", "cut", "s1")
        const list = part(panel, "shotRows")
        waitForRendering(list)

        const line = list.itemAtIndex(1)
        verify(line)
        mouseClick(line, 10, line.height / 2)

        compare(fake.selects, ["s2"])
    }

    function test_the_arrow_keys_move_the_selection_over_the_bands() {
        const panel = make("table", "shooting", "s3")
        const table = part(panel, "shotTable")
        part(panel, "shotRows").forceActiveFocus()

        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Up)

        compare(fake.selects, ["s2", "s1"])
    }

    function test_a_text_cell_is_edited_and_sent() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "lens"))
        const editor = part(panel, "cellEditor")
        compare(editor.text, "")
        type(editor, "100")
        editor.editingFinished()

        compare(fake.calls, [["s2", "lens", "100"]])
        compare(table.editId, "")
    }

    function test_a_cell_left_unchanged_edits_nothing() {
        const panel = make("table", "cut", "s2")

        part(panel, "shotTable").edit("s2", col(part(panel, "shotTable"), "description"))
        part(panel, "cellEditor").editingFinished()

        compare(fake.calls.length, 0)
    }

    function test_a_choice_cell_sends_the_choice() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "camera"))
        part(panel, "cellEditor").activated(0)

        compare(fake.calls, [["s2", "camera", "a"]])
        compare(table.editId, "")
    }

    // D-62: the camera cell is a search field; typing narrows the cameras and a pick is sent.
    function test_a_typed_text_narrows_the_cameras_of_the_camera_cell() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "camera"))
        const box = part(panel, "cellEditor")
        verify(box.activeFocus)
        verify(box.popupOpen)
        keyClick(Qt.Key_A, Qt.ControlModifier)
        keyClick("a")
        compare(box.matches.map(i => box.textAt(i)), ["A"])
        keyClick(Qt.Key_Return)

        compare(fake.calls, [["s2", "camera", "a"]])
        compare(table.editId, "")
    }

    // The list opens on the shot's own camera: Enter picks that one again, which sends nothing.
    function test_enter_in_the_camera_cell_keeps_the_camera() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "camera"))
        const box = part(panel, "cellEditor")
        verify(box.popupOpen)
        compare(box.highlighted, 1)
        keyClick(Qt.Key_Return)

        compare(fake.calls.length, 0)
        compare(table.editId, "")
    }

    function test_escape_ends_the_edit_of_the_camera_cell() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "camera"))
        verify(part(panel, "cellEditor").popupOpen)
        keyClick(Qt.Key_Escape)

        tryCompare(table, "editId", "")
        compare(fake.calls.length, 0)
    }

    function test_the_movement_cell_offers_the_movements_of_the_controller() {
        const panel = make("table", "cut", "s2")

        part(panel, "shotTable").edit("s2", col(part(panel, "shotTable"), "movement"))
        const box = part(panel, "cellEditor")
        compare(box.model, ["Statisch", "Schwenk", "Fahrt"])
        box.activated(1)

        compare(fake.calls, [["s2", "movement", "pan"]])
    }

    function test_escape_drops_the_edit() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "description"))
        const editor = part(panel, "cellEditor")
        type(editor, "anderer Text")
        keyClick(Qt.Key_Escape)

        compare(table.editId, "")
        compare(fake.calls.length, 0)
    }

    function test_enter_edits_the_current_cell() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")
        part(panel, "shotRows").forceActiveFocus()

        // The table starts on the number's column.
        for (let i = table.currentColumn; i < col(table, "description"); i++) {
            keyClick(Qt.Key_Right)
        }
        keyClick(Qt.Key_Return)

        compare(table.editId, "s2")
        compare(table.editColumn, col(table, "description"))
        verify(part(panel, "cellEditor").activeFocus)
    }

    // QtTest's clicks never add up to a double tap (it spaces them by the double-click time),
    // so the cell's `open`, which a double tap calls, is called.
    function test_a_double_tap_edits_the_cell() {
        const panel = make("table", "cut", "s1")
        const list = part(panel, "shotRows")
        waitForRendering(list)

        findChild(list.itemAtIndex(1), "cell-description").parent.open()

        compare(part(panel, "shotTable").editId, "s2")
        compare(part(panel, "shotTable").editColumn, col(part(panel, "shotTable"), "description"))
        compare(fake.selects, ["s2"])
    }

    function test_the_computed_cells_are_not_edited() {
        const panel = make("table", "cut", "s1")
        const table = part(panel, "shotTable")

        table.edit("s1", col(table, "from_s"))
        table.edit("s1", col(table, "duration"))

        compare(table.editId, "")
    }

    function test_a_lens_from_the_marks_is_not_edited() {
        const panel = make("table", "cut", "s1")
        const table = part(panel, "shotTable")
        const marked = Object.assign({}, tc.rows[0], { lens_from_marks: true })

        verify(!table.editable(marked, col(table, "lens")))
        verify(table.editable(tc.rows[0], col(table, "lens")))
    }

    function test_a_refused_cell_shows_the_model_value_again() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")
        const list = part(panel, "shotRows")
        waitForRendering(list)
        fake.accept = false

        table.edit("s2", col(table, "description"))
        type(part(panel, "cellEditor"), "anderer Text")
        part(panel, "cellEditor").editingFinished()

        compare(fake.calls.length, 1)
        compare(findChild(list.itemAtIndex(1), "cell-description").text, "Szene 12.2")
    }

    // D-05: the details of the selected shot sit on a card.
    function test_the_details_sit_on_a_card() {
        const panel = make("table", "cut", "s2")
        const card = part(panel, "shotDetailsCard")

        verify(card.visible)
        verify(card.width > 0 && card.height > 0)
        compare(card.color, KanteStyle.cardColor)
        verify(!part(make("table"), "shotDetailsCard").visible)
    }

    // The details of the selected shot stay under the list.
    function test_the_details_stay_under_the_list() {
        const panel = make("table", "cut", "s2")

        verify(part(panel, "numberField").visible)
        compare(part(panel, "numberField").text, "12.2")
        verify(part(panel, "numberField").mapToItem(panel, 0, 0).y > part(panel, "shotTable").mapToItem(panel, 0, 0).y)
    }

    // D-49: the scene head, the rare commands in a menu and nothing wider than the panel.

    readonly property var scene: ({ number: "14", heading: "INT. LEUCHTTURM GRAUFELD – WACHRAUM – NACHT",
                                    locationName: "Leuchtturm Graufeld", synopsis: "Eine Frau erwartet den Wärter." })

    function sized(width, props) {
        return createTemporaryObject(panelComponent, tc, Object.assign({ width: width }, props))
    }

    function test_the_scene_head_shows_number_heading_location_and_synopsis() {
        const panel = sized(480, { view: "tiles", scene: scene })

        verify(part(panel, "sceneHead").visible)
        compare(part(panel, "sceneHeading").text, "14 INT. LEUCHTTURM GRAUFELD – WACHRAUM – NACHT")
        compare(part(panel, "sceneLocation").text, "Drehort: Leuchtturm Graufeld")
        compare(part(panel, "sceneSynopsis").text, "Eine Frau erwartet den Wärter.")
        verify(part(panel, "sceneHead").mapToItem(panel, 0, 0).y < part(panel, "shotTiles").mapToItem(panel, 0, 0).y)
    }

    function test_the_scene_head_leaves_out_what_the_scene_lacks() {
        const bare = Object.assign({}, scene, { locationName: "", synopsis: "" })
        const panel = sized(480, { view: "table", scene: bare })

        verify(part(panel, "sceneHeading").visible)
        verify(!part(panel, "sceneLocation").visible)
        verify(!part(panel, "sceneSynopsis").visible)
        verify(!part(sized(480, { view: "table" }), "sceneHead").visible)
    }

    // The rare commands are in the menu, not in the head row.
    function test_version_and_renumber_are_in_the_menu() {
        const panel = make("tiles")
        const menu = part(panel, "moreShotMenu")

        verify(part(panel, "moreShotButton").visible)
        verify(part(menu, "versionShotButton"))
        verify(part(menu, "renumberShotsButton"))
        compare(findChild(part(panel, "newShotButton").parent, "versionShotButton"), null)
    }

    // Nothing sticks out at the right: head row, scene head and both lists stay inside the panel;
    // a switch wider than the panel itself starts a line of its own.
    function test_nothing_is_wider_than_a_narrow_panel() {
        for (const width of [200, 300, 360]) {
            for (const view of ["tiles", "table"]) {
                const panel = sized(width, { view: view, scene: scene })
                waitForRendering(panel)
                const names = ["newShotButton", "copyShotButton", "deleteShotButton", "moreShotButton", "viewSwitch", "orderSwitch", "sceneHead", "shotTiles", "shotTable"]
                for (const name of names) {
                    const item = part(panel, name)
                    const edge = item.mapToItem(panel, 0, 0).x
                    const right = edge + item.width
                    verify(right <= width + 0.5 || (name.endsWith("Switch") && edge <= part(panel, "viewSwitch").mapToItem(panel, 0, 0).x + 0.5),
                           name + " ends at " + right + " of " + width)
                }
            }
        }
    }

    function test_the_switches_wrap_in_a_narrow_panel() {
        const panel = sized(760, { view: "tiles" })
        const view = part(panel, "viewSwitch")
        const order = part(panel, "orderSwitch")
        compare(order.y, view.y)

        panel.width = view.width + 30

        tryVerify(() => order.y > view.y)
    }

    function test_the_tile_columns_follow_the_width() {
        const columns = width => part(sized(width, { view: "tiles" }), "shotTiles").columns

        compare(columns(200), 1)
        verify(columns(480) >= 2)
        verify(columns(960) > columns(480))
    }

    // D-49: the table's first column is the picture; size, rig and figures are chips.
    function test_the_table_starts_with_the_picture_and_has_chips() {
        const panel = make("table")
        const table = part(panel, "shotTable")

        compare(table.columns[0].key, "image")
        verify(col(table, "rig") > col(table, "size"))
        verify(col(table, "figures") > col(table, "rig"))
        waitForRendering(part(panel, "shotRows"))

        compare(part(panel, "chip-size-s1").text, "Totale")
        verify(part(panel, "chip-size-s1").visible)
        compare(part(panel, "chip-rig-s2").text, "Dolly")
        verify(part(panel, "chip-rig-s2").visible)
        verify(!part(panel, "chip-rig-s1").visible)
        verify(!part(panel, "cell-size").visible)
    }

    function test_the_figures_are_chips_in_their_colour() {
        const panel = make("table")
        waitForRendering(part(panel, "shotRows"))

        const chips = id => part(panel, "figureChips-" + id).children.filter(c => c.chipColor !== undefined && c.objectName === "" && c.visible)
        compare(chips("s1").length, 0)
        compare(chips("s2").map(c => c.text), ["Ilva", "Wärter"])
        compare(chips("s2")[0].chipColor, KanteStyle.labelColor("purple"))
    }

    Component {
        id: viewedTable
        ShotTable {
            width: 700
            height: 300
            texts: de
            controller: viewer
            shots: tc.rows.map(r => Object.assign({}, r, { image_url: r.id === "s3" ? "file:///x.png" : "" }))
            surfaceSource: Qt.resolvedUrl("StubSurface.qml")
        }
    }

    QtObject {
        id: viewer
        property int editRevision: 0
        property var views: []
        property var times: []

        function shotImage(id, widthPx, paletteJson) {
            views.push(id)
            times.push(Date.now())
            return "view " + id
        }
    }

    // The picture column shows the storyboard picture, else the camera's view as the tile does.
    function test_the_picture_column_shows_the_picture_or_the_view() {
        viewer.views = []
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))

        const view = findChild(table, "shotThumbView")
        tryVerify(() => viewer.views.indexOf("s1") >= 0)
        verify(findChild(table, "shotThumb-s3").visible)
        compare(viewer.views.indexOf("s3"), -1)
        verify(findChild(table, "shotThumb-s1"))

        const before = viewer.views.length
        viewer.editRevision++

        tryVerify(() => viewer.views.length > before)
    }

    // NF-05: a hidden table paints nothing, however often the plan changes.
    function test_a_hidden_table_makes_no_views() {
        viewer.views = []
        const table = createTemporaryObject(viewedTable, tc, { visible: false })
        waitForRendering(findChild(table, "shotRows"))

        viewer.editRevision++
        wait(400)

        compare(viewer.views.length, 0)
    }

    // NF-05: one view per tick, not all rows in one pass.
    function test_one_view_is_made_per_tick() {
        viewer.views = []
        viewer.times = []
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))
        tryVerify(() => viewer.views.length >= 2, 5000)

        for (let i = 1; i < viewer.times.length; i++) {
            verify(viewer.times[i] - viewer.times[i - 1] >= table.interval - 20,
                   "views " + (i - 1) + " and " + i + " are " + (viewer.times[i] - viewer.times[i - 1]) + " ms apart")
        }
    }

    // Only the picture column has a picture: no other cell loads the storyboard image.
    function test_only_the_picture_column_has_a_thumb() {
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))

        const thumbs = []
        const walk = item => {
            if (item.objectName === "shotThumb-s3") { thumbs.push(item) }
            Array.from(item.children).forEach(walk)
            if (item.contentItem) { walk(item.contentItem) }
        }
        walk(table)

        verify(thumbs.length >= 1)
        compare(new Set(thumbs).size, 1)
    }

    // Figures that do not fit give way to a "+n" chip; no chip is cut.
    function test_figures_that_do_not_fit_become_a_count() {
        const names = ["Ilva", "Wärter", "Elisabeth", "Burgvogt", "Gast"]
        const shots = tc.rows.map(r => Object.assign({}, r, { figures: names.map(n => ({ name: n, color: "purple" })) }))
        const table = createTemporaryObject(viewedTable, tc, { shots: shots })
        waitForRendering(findChild(table, "shotRows"))

        const row = findChild(table, "figureChips-s1")
        tryVerify(() => row.width > 0 && findChild(row, "moreFigures").visible)
        const chips = row.children.filter(c => c.chipColor !== undefined && c.visible && c.objectName === "")
        const more = findChild(row, "moreFigures")
        verify(chips.length >= 1 && chips.length < names.length)
        compare(more.text, "+" + (names.length - chips.length))
        for (const chip of chips.concat([more])) {
            verify(chip.x + chip.width <= row.width + 0.5, chip.text + " ends at " + (chip.x + chip.width) + " of " + row.width)
        }
    }

    // No shot list, as without a project: no rows, in either order.
    function test_an_empty_shot_list_lists_no_rows() {
        const list = fake.shotsJson
        const shooting = fake.shotsShootingJson
        fake.shotsJson = ""
        fake.shotsShootingJson = ""

        compare(make("tiles").listed, [])
        compare(make("table", "shooting").listed, [])

        fake.shotsJson = list
        fake.shotsShootingJson = shooting
    }
}
