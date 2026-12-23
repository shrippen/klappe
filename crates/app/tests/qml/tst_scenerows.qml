import QtQuick
import QtTest
import "../../qml"

// K-43: the scene list reuses its rows: after a change they are those of a new list, and the
// focus stays where it was, in a row, the filter or elsewhere.
TestCase {
    id: tc
    name: "SceneRows"
    width: 600
    height: 700
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string sceneId: ""
        property string status: ""
        property string projectJson: "{}"
        function selectScene(id) { return true }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: listComponent
        SceneList {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
        }
    }

    function row(list, id) {
        const view = findChild(list, "sceneRows")
        tryVerify(() => findChild(view, "scene." + id) !== null)
        return findChild(view, "scene." + id)
    }

    readonly property var three: JSON.stringify({
        scenes: ["INT. SAAL", "EXT. HOF", "INT. KELLER"].map((heading, i) =>
            ({ id: "t" + i, number: String(i + 1), heading: heading, inBook: true, plans: 0, shots: 0 })),
        strands: []
    })

    // The list has made its rows and settled.
    function settled(list) {
        const view = findChild(list, "sceneRows")
        view.forceLayout()
        wait(50)
    }

    function test_typing_in_the_filter_keeps_the_focus_there() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const filter = findChild(list, "sceneFilter")
        settled(list)
        mouseClick(row(list, "t0"), 40, 5)
        verify(row(list, "t0").activeFocus, "the click gave the row no focus")
        mouseClick(filter)

        for (const letter of ["h", "o", "f"]) {
            keyClick(letter)
            settled(list)
        }

        compare(filter.text, "hof")
        verify(filter.activeFocus)
    }

    function test_a_menu_opened_from_elsewhere_hands_no_focus_on() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const filter = findChild(list, "sceneFilter")
        const menu = findChild(list, "sceneMarkMenu")
        settled(list)
        row(list, "t2").forceActiveFocus()
        filter.forceActiveFocus()

        mouseClick(row(list, "t2"), 40, 5, Qt.RightButton)
        tryVerify(() => menu.opened)
        const project = JSON.parse(tc.three)
        project.scenes.splice(2, 1)
        fake.projectJson = JSON.stringify(project)
        menu.close()
        tryVerify(() => !menu.visible)
        settled(list)

        verify(filter.activeFocus)
    }

    function test_a_click_that_closes_the_menu_keeps_the_focus() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const filter = findChild(list, "sceneFilter")
        const menu = findChild(list, "sceneMarkMenu")
        settled(list)
        row(list, "t2").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        const project = JSON.parse(tc.three)
        project.scenes.splice(2, 1)
        fake.projectJson = JSON.stringify(project)

        mouseClick(filter)
        tryVerify(() => !menu.visible)
        settled(list)

        verify(filter.activeFocus)
    }

    function test_a_click_on_another_row_after_a_change_under_the_menu() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")
        settled(list)
        row(list, "t2").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        const project = JSON.parse(tc.three)
        project.scenes[1].heading = "EXT. GARTEN"
        fake.projectJson = JSON.stringify(project)

        mouseClick(row(list, "t0"), 40, 5)
        tryVerify(() => !menu.visible)
        settled(list)

        verify(row(list, "t0").activeFocus)
    }

    // The press alone chooses nothing: dragged off, the focus still goes to a row.
    function test_a_press_dragged_off_after_a_change_under_the_menu() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")
        settled(list)
        row(list, "t2").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        const project = JSON.parse(tc.three)
        project.scenes.splice(2, 1)
        fake.projectJson = JSON.stringify(project)

        mousePress(row(list, "t0"), 40, 5)
        mouseMove(list, 40, list.height - 5)
        mouseRelease(list, 40, list.height - 5)
        tryVerify(() => !menu.visible)
        settled(list)

        verify(row(list, "t1").activeFocus)
    }

    Component {
        id: otherWindow
        Window {
            width: 100
            height: 100
        }
    }

    // Activates another window, so no row of the list has the active focus.
    function leave() {
        const other = createTemporaryObject(otherWindow, null)
        other.show()
        other.requestActivate()
        tryVerify(() => other.active && !tc.Window.window.active)
        return other
    }

    function comeBack(other) {
        other.close()
        tc.Window.window.requestActivate()
        tryVerify(() => tc.Window.window.active)
    }

    function test_a_focused_row_that_goes_in_an_inactive_window_leaves_its_heir() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        settled(list)
        row(list, "t1").forceActiveFocus()
        const other = leave()

        const project = JSON.parse(tc.three)
        project.scenes.splice(1, 1)
        fake.projectJson = JSON.stringify(project)
        settled(list)
        // Its heir goes too, still away.
        project.scenes.splice(1, 1)
        fake.projectJson = JSON.stringify(project)
        settled(list)
        comeBack(other)

        tryVerify(() => row(list, "t0").activeFocus)
    }

    function test_the_filter_keeps_the_focus_over_a_change_in_an_inactive_window() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc)
        const filter = findChild(list, "sceneFilter")
        settled(list)
        row(list, "t1").forceActiveFocus()
        filter.forceActiveFocus()
        const other = leave()

        const project = JSON.parse(tc.three)
        project.scenes.splice(1, 1)
        fake.projectJson = JSON.stringify(project)
        settled(list)
        comeBack(other)

        tryVerify(() => filter.activeFocus)
    }

    function many(count) {
        return Array.from({ length: count }, (none, i) =>
            ({ id: "t" + i, number: String(i + 1), heading: "INT. " + i, inBook: true, plans: 0, shots: 0 }))
    }

    // A row that stays is left alone, so the list keeps its place under a scroll.
    function test_an_inactive_window_keeps_the_scroll_position_data() {
        return [{ tag: "another renamed", at: 120, moved: -1 }, { tag: "further down", at: 250, moved: -1 },
                { tag: "focused moved", at: 250, moved: 60 }]
    }

    function test_an_inactive_window_keeps_the_scroll_position(data) {
        const scenes = many(100)
        fake.projectJson = JSON.stringify({ scenes: scenes, strands: [] })
        const list = createTemporaryObject(listComponent, tc, { height: 400 })
        const view = findChild(list, "sceneRows")
        settled(list)
        mouseClick(row(list, "t3"), 40, 5)
        const other = leave()
        view.contentY = data.at
        settled(list)

        if (data.moved < 0) {
            scenes[50].heading = "EXT. GARTEN"
        } else {
            scenes.splice(data.moved, 0, ...scenes.splice(3, 1))
        }
        fake.projectJson = JSON.stringify({ scenes: scenes, strands: [] })
        settled(list)

        compare(view.contentY, data.at)
        comeBack(other)
        settled(list)
        compare(view.contentY, data.at)
    }

    Component {
        id: fieldComponent
        FocusScope {
            width: 100
            height: 30
            TextInput {
                objectName: "field"
                anchors.fill: parent
            }
        }
    }

    function test_a_field_focused_in_an_inactive_window_keeps_the_focus() {
        fake.projectJson = tc.three
        const list = createTemporaryObject(listComponent, tc, { height: 400 })
        const field = findChild(createTemporaryObject(fieldComponent, tc, { y: 500 }), "field")
        settled(list)
        row(list, "t1").forceActiveFocus()
        const other = leave()
        field.forceActiveFocus()

        const project = JSON.parse(tc.three)
        project.scenes.splice(1, 1)
        fake.projectJson = JSON.stringify(project)
        settled(list)
        comeBack(other)
        settled(list)

        verify(field.activeFocus)
    }

    // A tree of sections and scenes; the keys as `outline_info` numbers like sections.
    function keyed(entries) {
        const seen = {}
        return entries.map(e => {
            if (e.kind !== "section") {
                return e
            }
            seen[e.text] = (seen[e.text] ?? 0) + 1
            const nth = seen[e.text] > 1 ? "#" + seen[e.text] : ""
            return Object.assign({}, e, { key: "1" + e.text + nth })
        })
    }

    function keyOfEntry(e) {
        return e.kind === "section" ? "section:" + e.key : "scene:r" + e.line
    }

    function shownRows(list) {
        const view = findChild(list, "sceneRows")
        view.forceLayout()
        const out = []
        for (let i = 0; i < view.count; i++) {
            const item = view.itemAtIndex(i)
            out.push(item.objectName + " " + item.leadingText + " " + item.text)
        }
        return out
    }

    // A seeded generator, so a failing run can be repeated.
    property int seed: 0
    function roll(below) {
        seed = (seed * 75 + 74) % 65537
        return seed % below
    }

    // Inserts, removes, moves or renames one entry; titles repeat on purpose.
    function changed(entries, spare) {
        const out = entries.slice()
        const titles = ["Akt I", "Akt II"]
        const at = roll(out.length)
        const kind = roll(4)
        if (kind === 0 || out.length < 3) {
            const entry = spare.shift()
            out.splice(at, 0, entry.kind === "section"
                       ? Object.assign({}, entry, { text: titles[roll(2)] }) : entry)
        } else if (kind === 1) {
            out.splice(at, 1)
        } else if (kind === 2) {
            out.splice(roll(out.length), 0, out.splice(at, 1)[0])
        } else {
            const section = out.findIndex((e, i) => i >= at && e.kind === "section")
            if (section >= 0) {
                out[section] = Object.assign({}, out[section], { text: titles[roll(2)] })
            }
        }
        return out
    }

    function test_random_changes_leave_the_rows_of_a_new_list_data() {
        return [1, 2, 3, 4, 5, 6].map(n => ({ tag: "seed " + n, seed: n }))
    }

    function test_random_changes_leave_the_rows_of_a_new_list(data) {
        seed = data.seed
        const scenes = []
        const spare = []
        for (let line = 1; line <= 90; line++) {
            if (line % 3 === 0) {
                spare.push({ kind: "section", depth: 0, line: line, text: "Akt I", length: "" })
                continue
            }
            spare.push({ kind: "scene", depth: 0, line: line, text: "INT. " + line, length: "" })
            scenes.push({ id: "r" + line, number: String(line), heading: "INT. " + line, inBook: true,
                          plans: 0, shots: 0, line: line })
        }
        fake.projectJson = JSON.stringify({ scenes: scenes, strands: [] })

        let entries = spare.splice(0, 8)
        const list = createTemporaryObject(listComponent, tc, { height: 2000, outline: keyed(entries) })
        const view = findChild(list, "sceneRows")
        const filter = findChild(list, "sceneFilter")
        settled(list)

        for (let step = 0; step < 40; step++) {
            const before = keyed(entries).map(keyOfEntry)
            // A row has the focus, or the filter above.
            const held = roll(4) === 0 ? -1 : roll(view.count)
            if (held < 0) {
                filter.forceActiveFocus()
            } else {
                view.itemAtIndex(held).forceActiveFocus()
            }

            entries = changed(entries, spare)
            list.outline = keyed(entries)
            view.forceLayout()
            wait(1)

            const fresh = createTemporaryObject(listComponent, tc, { height: 2000, outline: keyed(entries) })
            const expected = shownRows(fresh)
            fresh.destroy()
            compare(shownRows(list), expected, "rows after step " + step)

            if (held < 0) {
                verify(filter.activeFocus, "the filter lost the focus in step " + step)
                continue
            }
            // Its own row, else the next that stayed, else the one before.
            const after = keyed(entries).map(keyOfEntry)
            const heir = before.slice(held).find(k => after.includes(k))
                ?? before.slice(0, held).reverse().find(k => after.includes(k))
            if (heir !== undefined) {
                verify(view.itemAtIndex(after.indexOf(heir)).activeFocus, "focus after step " + step)
            }
        }
    }
}
