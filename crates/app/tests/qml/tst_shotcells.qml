import QtQuick
import QtQuick.Controls as QQC2
import QtCore
import QtTest
import Kante
import "../../qml"

// The edit in a cell of the shot table: a text, a choice, the camera search, keys and refusals.
ShotListCase {
    id: tc
    name: "ShotCells"

    function test_a_text_cell_is_edited_and_sent() {
        const panel = make("table", "cut", "s2")
        const table = part(panel, "shotTable")

        table.edit("s2", col(table, "lens"))
        // D-71: working in the table never leaves it for the fields.
        verify(table.visible)
        const editor = part(panel, "cellEditor")
        compare(editor.text, "")
        type(editor, "100")
        editor.editingFinished()

        compare(fake.calls, [["s2", "lens", "100"]])
        compare(table.editId, "")
        verify(table.visible)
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
        verify(part(panel, "shotTable").visible, "the table stays")
        verify(!part(panel, "shotDetails").visible)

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
}
