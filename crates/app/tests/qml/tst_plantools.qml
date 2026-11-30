import QtQuick
import QtTest
import "../../qml"

// PlanTools: keys pick the tool, the modes (D-01) decide which tools the bar shows, the list shows
// only for the tool that needs it, and the controller is told tool and choice. The working mode
// is kept in the settings (scripts/check-qml.sh points XDG_CONFIG_HOME to a folder of its own).
TestCase {
    id: tc
    name: "PlanTools"
    width: 900
    height: 200
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property bool loaded: true
        property bool snappingOn: true
        property string gridName: "cm25"
        property var grids: []
        readonly property var choices: ({
            figure: [{ id: "elisabeth", name: "Elisabeth" }, { id: "burgvogt", name: "Burgvogt" }],
            object: [
                { kind: "table", label: "", group: "furniture", width_m: 1.6, depth_m: 0.9, shape: "rect", custom: false, uses: 1 },
                { kind: "chair", label: "", group: "furniture", width_m: 0.45, depth_m: 0.45, shape: "rect", custom: false, uses: 0 },
                { kind: "dolly", label: "", group: "camera", width_m: 1.2, depth_m: 0.8, shape: "rect", custom: false, uses: 0 },
                { kind: "thron", label: "Thron", group: "", width_m: 0.9, depth_m: 0.8, shape: "rect", custom: true, uses: 3 },
                { kind: "ruine", label: "Ruine", group: "Requisiten", width_m: 5, depth_m: 4, shape: "rect", custom: true, uses: 0 },
                { kind: "kelch", label: "Kelch", group: "Möbel", width_m: 0.1, depth_m: 0.1, shape: "rect", custom: true, uses: 0 }
            ],
            cameras: [{ id: "a", label: "A" }, { id: "b", label: "B" }],
            light: ["fresnel-650", "led-panel"],
            color: ["red", "orange", "yellow", "green", "cyan", "blue", "purple"],
            dash: ["solid", "dashed", "dotted"],
            fill: ["outline", "filled"],
            grid: [{ id: "cm5", step_m: 0.05 }, { id: "cm25", step_m: 0.25 }, { id: "m1", step_m: 1 }]
        })
        property string choicesJson: JSON.stringify(choices)
        property var tools: []
        property var snaps: []
        property var edits: []
        property var removed: []
        property bool accept: true
        property var styles: []
        property int cleared: 0
        property string status: ""
        property var characters: []

        function clearStatus() { status = "" }
        function sameFigureName(a, b) { return a.trim().toUpperCase() === b.trim().toUpperCase() }
        // The session's path: the new figure is in the next choices.
        function addCharacter(name, short, color, group, size) {
            const id = name.toLowerCase()
            const figure = choices.figure.concat([{ id: id, name: name }])
            choicesJson = JSON.stringify(Object.assign({}, choices, { figure: figure }))
            characters.push([name, short, color])
            return id
        }
        function clearSelection() { cleared++ }
        function setTool(tool, choice) {
            tools.push([tool, choice])
            return true
        }
        function setDrawStyle(color, dash, fill) {
            styles.push([color, dash, fill])
            return true
        }
        function editLibraryItem(kind, name, group) {
            edits.push([kind, name, group])
            return accept
        }
        function removeLibraryItem(kind) {
            removed.push(kind)
            return true
        }
        function setSnapping(on) {
            snaps.push(on)
        }
        function setGrid(name) {
            grids.push(name)
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: toolsComponent
        PlanTools {
            // D-47: the tools show words, so the bar needs the room of the wide step.
            width: 1700
            controller: fake
            texts: de
        }
    }

    // The settings need the names the app sets; the runner has none.
    function initTestCase() {
        Qt.application.organization = "klappe-test"
        Qt.application.domain = "klappe.test"
    }

    function init() {
        fake.choicesJson = JSON.stringify(fake.choices)
        fake.tools = []
        fake.snaps = []
        fake.edits = []
        fake.removed = []
        fake.accept = true
        fake.grids = []
        fake.gridName = "cm25"
        fake.styles = []
        fake.cleared = 0
        fake.characters = []

        // The settings keep the mode over the test cases: start each from the default.
        const stale = createTemporaryObject(toolsComponent, tc)
        stale.mode = "build"
        for (const name of ["objectBox", "figureBox", "cameraBox", "lightBox"]) {
            const box = findChild(stale, name)
            box.currentIndex = 0
            box.activated(0)
        }
        wait(50)
        stale.destroy()
        wait(50)
        fake.cleared = 0
    }

    function make() {
        const bar = createTemporaryObject(toolsComponent, tc)
        verify(bar)
        waitForRendering(bar)
        return bar
    }

    function shownNames(bar) {
        return bar.shown.map(e => e.tool.name)
    }

    function test_the_bar_starts_in_build_mode() {
        const bar = make()

        compare(bar.mode, "build")
        compare(shownNames(bar), ["select", "wall", "room", "door", "window", "object", "freeform", "height", "scale", "image", "measure"])
    }

    // D-01 (table "Werkzeuge je Modus"): each mode shows its tools; selecting and measuring are in all.
    function test_each_mode_shows_its_tools() {
        const bar = make()
        const wanted = {
            build: ["select", "wall", "room", "door", "window", "object", "freeform", "height", "scale", "image", "measure"],
            stage: ["select", "figure", "sketch", "measure"],
            resolve: ["select", "camera", "light", "measure"],
            draw: ["select", "note", "line", "arrow", "rect", "ellipse", "area", "measure"]
        }

        for (const mode of Object.keys(wanted)) {
            bar.mode = mode
            compare(shownNames(bar).slice().sort(), wanted[mode].slice().sort(), mode)
            for (const name of bar.names) {
                const button = findChild(bar, "tool." + name)
                compare(!!button && button.visible, wanted[mode].indexOf(name) >= 0, mode + " " + name)
            }
        }
    }

    function test_every_tool_is_in_a_mode() {
        const bar = make()
        const all = []
        for (const mode of bar.modes) {
            bar.mode = mode
            shownNames(bar).forEach(n => all.push(n))
        }

        compare(bar.names.filter(n => all.indexOf(n) < 0), [])
    }

    function test_the_mode_buttons_switch_the_bar() {
        const bar = make()
        const box = findChild(bar, "modeBox")

        compare(box.model, ["Set bauen", "Inszenieren", "Auflösen", "Zeichnen"])
        // Q3-09: the tooltip lists every tool of its mode, by the tool's own name.
        compare(box.tooltips[0], "Set bauen (1): Auswahl, Wand, Raum, Tür, Fenster, Objekt, Freie Form, Höhe, Maßstab, Bild, Messen")
        compare(box.tooltips[2], "Auflösen (3): Auswahl, Kamera, Licht, Messen")
        for (let i = 0; i < bar.modes.length; i++) {
            bar._modeTools(bar.modes[i]).forEach(name =>
                verify(box.tooltips[i].indexOf(bar.texts.t("tool." + name)) > 0, bar.modes[i] + ": " + name))
        }
        box.select(3)

        compare(bar.mode, "draw")
        compare(box.currentIndex, 3)
        verify(findChild(bar, "tool.arrow").visible)
        verify(!findChild(bar, "tool.wall") || !findChild(bar, "tool.wall").visible)
    }

    // Q1-04: the card of the selection goes with a change of mode.
    function test_a_change_of_mode_clears_the_selection() {
        const bar = make()
        fake.cleared = 0

        bar.mode = "stage"
        compare(fake.cleared, 1)

        bar.mode = "stage"
        compare(fake.cleared, 1)
    }

    // A tool key that takes its mode along keeps the selection: W with a wall selected.
    function test_a_tool_key_of_another_mode_keeps_the_selection() {
        const bar = make()
        bar.mode = "draw"
        fake.cleared = 0

        keyClick(Qt.Key_W)

        compare(bar.mode, "build")
        compare(fake.cleared, 0)
    }

    function test_keys_1_to_4_pick_the_mode() {
        const bar = make()
        const keys = [[Qt.Key_2, "stage"], [Qt.Key_3, "resolve"], [Qt.Key_4, "draw"], [Qt.Key_1, "build"]]

        for (const [key, mode] of keys) {
            keyClick(key)
            compare(bar.mode, mode)
            compare(findChild(bar, "modeBox").currentIndex, bar.modes.indexOf(mode))
        }
    }

    function test_the_key_of_a_tool_of_another_mode_switches_the_mode() {
        const bar = make()

        keyClick(Qt.Key_C)
        compare(bar.mode, "resolve")
        compare(bar.tool, "camera")
        compare(fake.tools[fake.tools.length - 1], ["camera", ""])

        keyClick(Qt.Key_N)
        compare(bar.mode, "draw")
        compare(bar.tool, "note")

        keyClick(Qt.Key_W)
        compare(bar.mode, "build")
        compare(bar.tool, "wall")
    }

    function test_selecting_and_measuring_keep_the_mode() {
        const bar = make()

        for (const mode of bar.modes) {
            bar.mode = mode
            keyClick(Qt.Key_D)
            compare(bar.tool, "measure", mode)
            compare(bar.mode, mode)
            keyClick(Qt.Key_V)
            compare(bar.tool, "select", mode)
            compare(bar.mode, mode)
        }
    }

    function test_a_mode_without_the_tool_falls_back_to_select() {
        const bar = make()
        bar.tool = "wall"

        bar.mode = "stage"

        compare(bar.tool, "select")
        compare(fake.tools[fake.tools.length - 1], ["select", ""])
    }

    function test_a_mode_keeps_a_tool_it_shows() {
        const bar = make()
        keyClick(Qt.Key_D)

        bar.mode = "draw"

        compare(bar.tool, "measure")
    }

    function test_a_locked_bar_ignores_the_mode_keys() {
        const bar = make()
        bar.enabled = false

        keyClick(Qt.Key_3)
        compare(bar.mode, "build")
    }

    function test_the_mode_is_kept_over_a_restart() {
        const first = make()
        first.mode = "draw"
        // The settings store on the next turn of the event loop; a destroyed bar is gone after one.
        wait(50)
        first.destroy()
        wait(50)

        const second = make()

        compare(second.mode, "draw")
        compare(findChild(second, "modeBox").currentIndex, 3)
        compare(second.tool, "select")
    }

    function test_select_is_the_first_tool() {
        const bar = make()

        compare(bar.tool, "select")
        compare(bar.choice, "")
        compare(fake.tools[0], ["select", ""])
    }

    function test_keys_pick_the_tool() {
        const bar = make()
        const keys = [[Qt.Key_W, "wall"], [Qt.Key_Q, "room"], [Qt.Key_T, "door"], [Qt.Key_X, "window"], [Qt.Key_O, "object"], [Qt.Key_U, "freeform"], [Qt.Key_H, "height"], [Qt.Key_F, "figure"],
                      [Qt.Key_C, "camera"], [Qt.Key_L, "light"], [Qt.Key_M, "scale"], [Qt.Key_D, "measure"],
                      [Qt.Key_N, "note"], [Qt.Key_I, "line"], [Qt.Key_A, "arrow"],
                      [Qt.Key_B, "rect"], [Qt.Key_E, "ellipse"], [Qt.Key_P, "area"],
                      [Qt.Key_V, "select"]]

        for (const [key, tool] of keys) {
            keyClick(key)
            compare(bar.tool, tool)
        }
    }

    // LH-120: Shift+P is the sketch pen (P is the area); its clear button shows with the pen only.
    function test_shift_p_picks_the_sketch_pen_and_its_clear_button_shows() {
        const bar = make()
        keyClick(Qt.Key_P)
        compare(bar.tool, "area")

        keyClick(Qt.Key_P, Qt.ShiftModifier)

        compare(bar.tool, "sketch")
        compare(bar.keys[bar.names.indexOf("sketch")], "Shift+P")
        compare(bar.mode, "stage")
        verify(findChild(bar, "sketchClear").visible)
        bar.tool = "select"
        verify(!findChild(bar, "sketchClear").visible)
    }

    function test_shift_b_picks_the_image_tool() {
        const bar = make()

        keyClick(Qt.Key_B, Qt.ShiftModifier)

        compare(bar.tool, "image")
        compare(bar.keys[bar.names.indexOf("image")], "Shift+B")
    }

    function test_the_measure_button_picks_the_tool() {
        const bar = make()
        const button = findChild(bar, "tool.measure")

        verify(button)
        compare(button.text, "Messen")
        mouseClick(button)

        compare(bar.tool, "measure")
        verify(button.checked)
        compare(fake.tools[fake.tools.length - 1], ["measure", ""])
    }

    // Review of PR 20: while the backup question locks the bar, keys changed the tool.
    function test_a_locked_bar_ignores_keys() {
        const bar = make()
        bar.enabled = false

        keyClick(Qt.Key_W)
        compare(bar.tool, "select")
    }

    function test_the_list_shows_for_its_tool_only() {
        const bar = make()
        const shown = () => ["objectBox", "figureBox", "cameraBox", "lightBox"].filter(n => findChild(bar, n).visible)

        compare(shown(), [])
        bar.tool = "object"
        compare(shown(), ["objectBox"])
        bar.tool = "figure"
        compare(shown(), ["figureBox"])
        bar.tool = "camera"
        compare(shown(), ["cameraBox"])
        bar.tool = "light"
        compare(shown(), ["lightBox"])
        bar.tool = "wall"
        compare(shown(), [])
    }

    function test_the_choice_goes_to_the_controller() {
        const bar = make()

        bar.tool = "figure"
        compare(bar.choice, "elisabeth")
        compare(fake.tools[fake.tools.length - 1], ["figure", "elisabeth"])

        findChild(bar, "figureBox").currentIndex = 1
        compare(bar.choice, "burgvogt")
        compare(fake.tools[fake.tools.length - 1], ["figure", "burgvogt"])

        bar.tool = "light"
        compare(bar.choice, "fresnel-650")
    }

    /// No camera picked: a click sets a new camera; a picked one gets the next mark.
    function test_the_camera_tool_picks_a_camera_or_a_new_one() {
        const bar = make()
        const box = findChild(bar, "cameraBox")

        bar.tool = "camera"
        compare(box.model.map(c => c.text), ["Neue Kamera", "A", "B"])
        compare(bar.choice, "")
        compare(fake.tools[fake.tools.length - 1], ["camera", ""])

        box.currentIndex = 2
        compare(bar.choice, "b")
        compare(fake.tools[fake.tools.length - 1], ["camera", "b"])
    }

    // LH-19: colour and line style for every drawing tool, the fill only where there is an inside.
    function test_the_style_shows_for_the_drawing_tools() {
        const bar = make()
        const shown = () => ["colorPicker", "dashBox", "fillBox"].filter(n => findChild(bar, n).visible)

        compare(shown(), [])
        for (const tool of ["line", "arrow"]) {
            bar.tool = tool
            compare(shown(), ["colorPicker", "dashBox"], tool)
        }
        for (const tool of ["rect", "ellipse", "area"]) {
            bar.tool = tool
            compare(shown(), ["colorPicker", "dashBox", "fillBox"], tool)
        }
        bar.tool = "wall"
        compare(shown(), [])
    }

    function test_the_style_goes_to_the_controller() {
        const bar = make()
        bar.tool = "rect"

        compare(fake.styles[fake.styles.length - 1], ["red", "solid", "outline"])

        findChild(bar, "colorPicker").picked(5)
        compare(fake.styles[fake.styles.length - 1], ["blue", "solid", "outline"])

        const dash = findChild(bar, "dashBox")
        dash.currentIndex = 2
        dash.activated(2)
        compare(fake.styles[fake.styles.length - 1], ["blue", "dotted", "outline"])

        const fill = findChild(bar, "fillBox")
        fill.currentIndex = 1
        fill.activated(1)
        compare(fake.styles[fake.styles.length - 1], ["blue", "dotted", "filled"])
    }

    function test_the_style_controls_have_translated_names() {
        const bar = make()
        bar.tool = "area"

        compare(findChild(bar, "dashBox").textAt(1), "Gestrichelt")
        compare(findChild(bar, "fillBox").textAt(1), "Gefüllt")
    }

    // D-48: snapping and the grid are the plan's controls (PlanControls), not the tool bar's.
    function test_snapping_and_grid_are_not_in_the_tool_bar() {
        const bar = make()

        compare(findChild(bar, "snapButton"), null)
        compare(findChild(bar, "gridBox"), null)
    }

    // LH-101, LH-122: the hint line says what the next click does and that the tool stays.
    function test_the_hint_names_the_click_and_that_the_tool_stays() {
        const bar = make()
        compare(bar.hint, "")

        bar.tool = "wall"
        compare(bar.hint, "Ziehen zeichnet eine Wand. Das Werkzeug bleibt für weitere aktiv, Esc wählt die Auswahl.")

        bar.tool = "object"
        verify(bar.hint.indexOf("Klick setzt Tisch.") === 0, bar.hint)
        bar.tool = "figure"
        verify(bar.hint.indexOf("Klick setzt den nächsten Mark von Elisabeth.") === 0, bar.hint)
        bar.tool = "camera"
        verify(bar.hint.indexOf("Klick setzt eine neue Kamera.") === 0, bar.hint)
        findChild(bar, "cameraBox").currentIndex = 2
        verify(bar.hint.indexOf("Klick setzt den nächsten Mark von Kamera B.") === 0, bar.hint)

        bar.tool = "measure"
        verify(bar.hint.indexOf("Das Werkzeug bleibt") < 0, bar.hint)
        verify(bar.hint.indexOf("Esc wählt die Auswahl.") > 0, bar.hint)

        bar.tool = "select"
        compare(bar.hint, "")
    }

    function test_a_tool_without_anything_to_set_says_so() {
        fake.choicesJson = JSON.stringify(Object.assign({}, fake.choices, { figure: [] }))
        const bar = make()

        bar.tool = "figure"

        compare(bar.hint, "Wähle in der Liste, was gesetzt wird.")
    }

    // LH-123: a new list keeps the pick of each tool.
    function test_a_new_list_keeps_the_pick() {
        const bar = make()
        const picks = [["figureBox", "figure", 1, "burgvogt"], ["cameraBox", "camera", 2, "b"], ["lightBox", "light", 1, "led-panel"]]

        for (const [name, tool, index, value] of picks) {
            bar.tool = tool
            const box = findChild(bar, name)
            box.currentIndex = index
            box.activated(index)
        }
        fake.choicesJson = JSON.stringify(Object.assign({}, fake.choices, { cameras: fake.choices.cameras.concat([{ id: "c", label: "C" }]) }))
        fake.choicesJson = JSON.stringify(Object.assign({}, fake.choices, { figure: fake.choices.figure.slice() }))

        for (const [name, tool, index, value] of picks) {
            bar.tool = tool
            compare(bar.choice, value, name)
        }
    }

    // LH-123: and so does the next start: the settings keep the pick of each list.
    function test_the_picks_outlive_the_bar() {
        const bar = make()
        const picks = [["objectBox", "object", 1, ""], ["figureBox", "figure", 1, "burgvogt"], ["cameraBox", "camera", 2, "b"], ["lightBox", "light", 1, "led-panel"]]

        for (const pick of picks) {
            bar.tool = pick[1]
            const box = findChild(bar, pick[0])
            box.currentIndex = pick[2]
            box.activated(pick[2])
            // The object list is sorted by group: its entry 1 is whatever it is.
            pick[3] = bar.choice
        }
        compare(picks[0][3], findChild(bar, "objectBox").model[1].value)
        bar.destroy()
        wait(50)

        const again = make()
        for (const [name, tool, index, value] of picks) {
            again.tool = tool
            compare(again.choice, value, name)
        }
    }

    // Q3-06: the figure list ends with "New figure …"; it opens the character form, and the new
    // figure is the pick afterwards.
    function test_a_new_figure_is_made_from_the_figure_list() {
        const bar = make()
        bar.tool = "figure"
        const box = findChild(bar, "figureBox")
        compare(box.model[box.model.length - 1].text, "Neue Figur …")
        compare(box.model.length, 3)

        box.currentIndex = 1
        box.activated(1)
        compare(bar.choice, "burgvogt")
        box.currentIndex = 2
        box.activated(2)
        const dialog = findChild(bar, "figureDialog")
        tryVerify(() => dialog.visible)
        compare(box.currentIndex, 1)
        compare(bar.choice, "burgvogt")

        const form = findChild(dialog, "characterForm")
        findChild(form, "nameField").text = "Graf"
        findChild(form, "shortField").text = "G"
        findChild(form, "apply").clicked()

        compare(fake.characters.length, 1)
        compare(fake.characters[0][0], "Graf")
        tryVerify(() => !dialog.visible)
        compare(bar.choice, "graf")
        compare(box.currentText, "Graf")
    }

    // Without a figure the list holds only "New figure …", and it is no pick.
    function test_the_new_figure_entry_is_no_pick() {
        fake.choicesJson = JSON.stringify(Object.assign({}, fake.choices, { figure: [] }))
        const bar = make()
        bar.tool = "figure"
        const box = findChild(bar, "figureBox")

        compare(box.model.length, 1)
        compare(bar.choice, "")
        compare(box.placeholderText, "Keine Figuren im Projekt")
    }

    // Types `text` key by key into the item that has the focus.
    function typeKeys(text) {
        for (const c of text) {
            keyClick(c)
        }
    }

    // D-62: the figures and the cameras narrow while typing; the pick is the tool's choice.
    function test_typing_narrows_the_figures_and_the_cameras() {
        const bar = make()
        bar.tool = "figure"
        const figures = findChild(bar, "figureBox")
        figures.forceActiveFocus()
        verify(figures.activeFocus)
        typeKeys("burg")
        compare(figures.matches, [1])
        keyClick(Qt.Key_Return)
        compare(bar.choice, "burgvogt")
        compare(fake.tools[fake.tools.length - 1], ["figure", "burgvogt"])

        bar.tool = "camera"
        const cameras = findChild(bar, "cameraBox")
        cameras.forceActiveFocus()
        verify(cameras.activeFocus)
        keyClick(Qt.Key_A, Qt.ControlModifier)
        typeKeys("b")
        compare(cameras.matches.map(i => cameras.textAt(i)), ["B"])
        keyClick(Qt.Key_Return)
        compare(bar.choice, "b")
        compare(fake.tools[fake.tools.length - 1], ["camera", "b"])
    }
}
