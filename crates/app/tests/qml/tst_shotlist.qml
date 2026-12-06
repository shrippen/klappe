import QtQuick
import QtQuick.Controls as QQC2
import QtCore
import QtTest
import Kante
import "../../qml"

// The shot area's list (D-05, LH-70, LH-72): tiles and table, the switches between them and the
// selection. Each view also leaves a picture in the temp folder (TMPDIR).
ShotListCase {
    id: tc
    name: "ShotList"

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

    // D-71 (owner, 06.12.): a shot picked from outside (plan, timeline, script chip, tiles) shows
    // its fields instead of the list, in the same panel; the buttons of the head stay.
    function test_a_pick_from_outside_shows_the_fields_in_place_of_the_list() {
        for (const view of ["table", "tiles"]) {
            const panel = make(view, "cut", "s2")
            const list = part(panel, view === "table" ? "shotTable" : "shotTiles")
            verify(list.visible, "the list shows first")

            fake.selectShot("s2")

            verify(part(panel, "shotDetails").visible, "the fields show")
            verify(!list.visible, view + " is hidden")
            verify(part(panel, "backToList").visible)
            verify(part(panel, "newShotButton").visible && part(panel, "copyShotButton").visible)
            compare(part(panel, "numberField").text, "12.2")
            tryVerify(() => part(panel, "shotDetails").height > panel.height / 2, 2000, "the fields fill the panel")
        }
    }

    // Nothing selected: the list fills the panel under its head and there is no way back.
    function test_without_a_shot_the_list_fills_the_panel() {
        for (const view of ["table", "tiles"]) {
            const panel = make(view, "cut", "")
            const list = part(panel, view === "table" ? "shotTable" : "shotTiles")
            const bottom = list.mapToItem(panel, 0, list.height).y

            verify(list.visible)
            verify(list.height > panel.height / 2)
            fuzzyCompare(bottom, panel.height, 1, view + " ends at " + bottom + " of " + panel.height)
            verify(!part(panel, "backToList").visible)
        }
    }

    // Inside the table nothing opens the fields: click, arrows and a cell's edit select as before.
    function test_working_in_the_table_keeps_the_table() {
        const panel = make("table", "cut", "s1")
        const table = part(panel, "shotTable")
        const rows = part(panel, "shotRows")
        waitForRendering(rows)

        mouseClick(rows.itemAtIndex(1), 10, rows.itemAtIndex(1).height / 2)
        rows.forceActiveFocus()
        keyClick(Qt.Key_Down)
        table.edit("s3", col(table, "description"))

        compare(fake.selects, ["s2", "s2", "s3"])
        verify(table.visible)
        verify(!part(panel, "shotDetails").visible)
    }

    // The fields open from the table on request: the "Felder" button (with a shot selected) and
    // Ctrl+Enter on a row.
    function test_the_fields_open_from_the_table_on_request() {
        const none = make("table", "cut", "")
        verify(!part(none, "openFields").enabled, "no shot, no button")

        const panel = make("table", "cut", "s2")
        verify(part(panel, "openFields").enabled)
        part(panel, "openFields").clicked()
        verify(part(panel, "shotDetails").visible)

        part(panel, "backToList").clicked()
        verify(part(panel, "shotTable").visible)
        part(panel, "shotRows").forceActiveFocus()
        keyClick(Qt.Key_Return, Qt.ControlModifier)
        verify(part(panel, "shotDetails").visible, "Ctrl+Enter opens the selected shot")
    }

    // "Zur Liste" and Esc in a field bring the list back at full height, the shot still selected, the
    // keyboard in the list; the same shot from outside opens the fields again.
    function test_back_shows_the_list_again_with_the_shot_selected() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")
        fake.selectShot("s2")

        part(panel, "backToList").clicked()

        verify(table.visible)
        verify(!part(panel, "shotDetails").visible)
        compare(table.selectedId, "s2")
        compare(panel.shot.id, "s2")
        tryVerify(() => Math.abs(table.mapToItem(panel, 0, table.height).y - panel.height) < 1.5, 2000, "the list has the full height")
        verify(part(panel, "shotRows").activeFocus, "the rows have the keyboard")

        fake.selectShot("s2")
        verify(part(panel, "shotDetails").visible, "the same shot again opens its fields")

        part(panel, "numberField").forceActiveFocus()
        keyClick(Qt.Key_Escape)
        verify(table.visible, "Esc in a field shows the list")
        verify(!part(panel, "shotDetails").visible)
    }

    // After going back the hidden fields keep no keyboard: a key changes nothing.
    function test_after_back_a_key_changes_no_shot() {
        const panel = make("table", "cut", "s2")
        fake.selectShot("s2")
        part(panel, "numberField").forceActiveFocus()
        fake.calls = []

        keyClick(Qt.Key_Escape)
        keyClick("x")
        keyClick(Qt.Key_Backspace)

        compare(fake.calls, [])
        verify(part(panel, "shotRows").activeFocus, "the rows have the keyboard")
        part(panel, "openFields").clicked()
        part(panel, "backToList").forceActiveFocus()
        part(panel, "backToList").clicked()
        verify(part(panel, "shotRows").activeFocus, "the rows have the keyboard")
    }

    // Tiles: a click is a pick from outside the table and opens the fields; back focuses the tiles.
    function test_a_tile_opens_the_fields_and_back_focuses_the_tiles() {
        const panel = make("tiles", "cut", "s1")

        fake.selectShot("s2")
        verify(part(panel, "shotDetails").visible)
        part(panel, "backToList").clicked()

        verify(part(panel, "shotTiles").visible)
        verify(!part(panel, "numberField").activeFocus, "the hidden fields keep no keyboard")
    }

    // None selected shows the list; an edit of the selected shot does not change what shows.
    function test_none_shows_the_list_and_an_edit_keeps_the_state() {
        const panel = make("table", "cut", "s2")
        fake.selectShot("s2")

        panel.shot = Object.assign({}, panel.shot, { description: "neu" })
        verify(part(panel, "shotDetails").visible)

        panel.shot = null
        verify(part(panel, "shotTable").visible)
        verify(!part(panel, "shotDetails").visible)

        panel.shot = tc.rows.find(r => r.id === "s3")
        verify(part(panel, "shotTable").visible, "a shot selected without a pick shows the list")
    }

    // Whether `item` is `root` or below it.
    function inside(item, root) {
        for (let p = item; p; p = p.parent) {
            if (p === root) {
                return true
            }
        }
        return false
    }

    // The fields took the keyboard from the list: stray keys edit nothing.
    function checkKeysEditNothing(panel) {
        const fields = part(panel, "shotDetails")
        verify(inside(panel.Window.window.activeFocusItem, fields), "the keyboard is in the fields")
        fake.calls = []
        fake.selects = []

        keyClick(Qt.Key_Down)
        keyClick(Qt.Key_Return)
        keyClick("7")
        keyClick(Qt.Key_Return)

        compare(fake.calls, [])
        compare(fake.selects, [])
    }

    function test_ctrl_enter_moves_the_keyboard_into_the_fields() {
        const panel = make("table", "cut", "s2")
        part(panel, "shotRows").forceActiveFocus()

        keyClick(Qt.Key_Return, Qt.ControlModifier)

        verify(part(panel, "shotDetails").visible)
        checkKeysEditNothing(panel)
    }

    function test_a_pick_from_outside_moves_the_keyboard_from_the_list() {
        const panel = make("table", "cut", "s2")
        part(panel, "shotRows").forceActiveFocus()

        fake.selectShot("s2")

        checkKeysEditNothing(panel)
    }

    // Focus elsewhere (the plan, the timeline, a button) stays where it is.
    function test_a_pick_leaves_the_keyboard_elsewhere() {
        const panel = make("table", "cut", "s2")
        const button = part(panel, "newShotButton")
        button.forceActiveFocus()

        fake.selectShot("s2")

        verify(part(panel, "shotDetails").visible)
        verify(button.activeFocus, "the keyboard stays")
    }

    // A new, copied or versioned shot is selected by the controller without a pick: its fields open.
    function test_a_new_copied_or_versioned_shot_opens_its_fields() {
        let panel = make("table", "cut", "s2")
        part(panel, "copyShotButton").clicked()
        verify(part(panel, "shotDetails").visible, "copy")

        panel = make("table", "cut", "s2")
        part(panel, "versionShotButton").triggered()
        verify(part(panel, "shotDetails").visible, "version")

        panel = make("table", "cut", "s2")
        part(panel, "newShotButton").clicked()
        part(panel, "newShotDialog").accept()
        verify(part(panel, "shotDetails").visible, "new")

        panel = make("table", "cut", "")
        part(panel, "newShotButton").clicked()
        part(panel, "newShotDialog").accept()
        verify(!part(panel, "shotDetails").visible, "no shot appears in the fake: nothing to show")
    }

    // The window's own shortcuts of the plan (PlanKeys): they must not reach the plan from the card.
    property int deletes: 0
    property int escapes: 0
    property bool planKeysOn: false
    Shortcut { sequence: "Delete"; enabled: tc.planKeysOn; onActivated: tc.deletes++ }
    Shortcut { sequence: "Escape"; enabled: tc.planKeysOn; onActivated: tc.escapes++ }

    // S (or the palette) with the keyboard in the rows: the dialog takes it, and when it closes the
    // keyboard goes to the new shot's card, not back to the hidden rows.
    function test_a_new_shot_from_the_rows_moves_the_keyboard_to_the_card() {
        const panel = make("table", "cut", "s2")
        part(panel, "shotRows").forceActiveFocus()

        keyClick(Qt.Key_S)
        const dialog = part(panel, "newShotDialog")
        verify(dialog.opened)
        dialog.accept()

        verify(part(panel, "shotDetails").visible)
        tryVerify(() => !dialog.visible)
        tryVerify(() => inside(panel.Window.window.activeFocusItem, part(panel, "shotDetails")), 2000, "the keyboard is in the card")
        checkKeysEditNothing(panel)
    }

    // On the card the plan's keys stay with the card; Esc always goes back to the list.
    function test_the_plans_keys_do_not_reach_the_plan_from_the_card() {
        const panel = make("table", "cut", "s2")
        fake.selectShot("s2")
        tc.deletes = 0
        tc.escapes = 0
        tc.planKeysOn = true
        part(panel, "shotDetails").forceActiveFocus()

        keyClick(Qt.Key_Delete)
        keyClick(Qt.Key_R)
        keyClick(Qt.Key_G)
        compare(tc.deletes, 0, "Delete reached the plan")
        verify(part(panel, "shotDetails").visible)

        keyClick(Qt.Key_Escape)
        verify(part(panel, "shotTable").visible, "Esc returns the list")
        compare(tc.escapes, 0, "Esc reached the plan")
        tc.planKeysOn = false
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
