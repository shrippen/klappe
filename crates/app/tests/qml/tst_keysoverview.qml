import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import "../../qml"

// NF-06: the overview of the keys (Help › Keyboard shortcuts, F1) lists every command of the
// palette that has a key, grouped as the palette groups them, and the palette's own key.
TestCase {
    id: tc
    name: "KeysOverview"
    width: 1000
    height: 700
    when: windowShown
    visible: true

    FakeHeaderController { id: fake }

    QtObject {
        id: fakeTools
        property string tool: "select"
        property string mode: "build"
        property bool enabled: true
        readonly property var names: ["select", "wall", "camera"]
        readonly property var keys: ["V", "W", "C"]
        readonly property var modes: ["build", "stage", "resolve", "draw"]
        readonly property var modeKeys: ["1", "2", "3", "4"]
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: headerComponent
        AppHeader {
            controller: fake
            texts: de
            tools: fakeTools
            width: tc.width
        }
    }

    function init() {
        fake.loaded = true
        fake.sceneId = "s12"
        fake.viewFree = false
        fake.missingHeights = 0
        fake.selectedKey = ""
        fake.selectedShot = ""
        fake.plan = "plan-a"
        fake.projectJson = JSON.stringify({ scenes: fake.scenes, plans: fake.plans, plan: fake.plan, formats: fake.formats })
        fakeTools.enabled = true
    }

    function make() {
        const header = createTemporaryObject(headerComponent, tc)
        verify(header)
        return header
    }

    function overviewOf(header) {
        const found = findChild(header, "keysOverview")
        verify(found)
        return found
    }

    function caps(keys) {
        return typeof keys === "string" ? [keys] : Array.from(keys)
    }

    // The overview is built from the palette's list: whatever gets a key there is here too,
    // with the same key under the same group.
    function test_every_palette_command_with_a_key_is_listed() {
        const header = make()
        const listed = overviewOf(header).entries
        const keyed = header.commandPalette.commands.filter(c => c.keys && caps(c.keys).length > 0)
        verify(keyed.length > 20, "the palette has keys: " + keyed.length)

        for (const c of keyed) {
            const entry = listed.find(e => e.id === c.id)
            verify(entry, c.id + " is missing")
            compare(caps(entry.keys), caps(c.keys), c.id)
            compare(entry.group, c.group, c.id)
        }
    }

    // A command that a key runs shows that key: the shortcut is the only place a key is written.
    // Space / K is the one command that names more than its shortcut.
    function test_every_command_with_a_shortcut_shows_it() {
        const header = make()
        const shortcut = header.entries.filter(a => a.shortcut)
        verify(shortcut.length > 20, "commands with a shortcut: " + shortcut.length)

        for (const a of shortcut) {
            verify(caps(a.keys).length > 0, a.cmd + " shows no key")
            if (a.cmd !== "playback.toggle") {
                compare(a.keys, header.keyName(a.shortcut), a.cmd)
            }
        }
    }

    function test_commands_without_a_key_stay_out() {
        const header = make()
        const listed = overviewOf(header).entries

        verify(!listed.some(e => e.id === "project.edit"))
        verify(!listed.some(e => e.id.startsWith("scene:")))
        verify(listed.every(e => caps(e.keys).length > 0))
    }

    // The palette's own key and the overview's are listed with the rest.
    function test_the_palette_key_and_f1_are_listed() {
        const header = make()
        const listed = overviewOf(header).entries

        const palette = listed.find(e => e.keys === "Strg+K")
        verify(palette)
        compare(palette.text, "Befehle")
        const help = listed.find(e => e.id === "help.keys")
        compare(help.keys, "F1")
        compare(help.group, "Hilfe")
    }

    // Groups stand in the order they first appear in the palette, each group once.
    function test_groups_follow_the_palette() {
        const header = make()
        const overview = overviewOf(header)
        const headings = overview.rows.filter(r => r.header).map(r => r.text)

        compare(headings[0], "Modus")
        compare(headings[1], "Werkzeuge")
        compare(new Set(headings).size, headings.length)
        const order = []
        for (const c of header.commandPalette.commands) {
            if (c.keys && order.indexOf(c.group) < 0 && headings.indexOf(c.group) >= 0) {
                order.push(c.group)
            }
        }
        compare(headings.slice(0, order.length), order)
        compare(overview.rows.filter(r => !r.header).length, overview.entries.length)
    }

    function test_f1_opens_the_overview() {
        const header = make()
        const overview = overviewOf(header)

        keyClick(Qt.Key_F1)

        tryCompare(overview, "opened", true)
        compare(overview.title, "Tastenkürzel")
        const list = findChild(overview.contentItem, "keysList") || findChild(overview, "keysList")
        verify(list)
        compare(list.count, overview.rows.length)
        overview.close()
    }

    function test_the_help_menu_opens_the_overview() {
        const header = make()
        const button = findChild(header, "helpMenu")
        verify(button.visible)
        compare(button.text, "Hilfe")
        button.menu.open()
        const item = findChild(button.menu.contentItem, "keys") || findChild(button.menu, "keys")
        verify(item)
        compare(item.text, "Tastenkürzel")

        // Not a click: a theme with native menus takes none from a test.
        item.action.trigger()
        button.menu.close()

        tryCompare(overviewOf(header), "opened", true)
        overviewOf(header).close()
    }

    function test_the_palette_opens_the_overview() {
        const header = make()

        header.run("help.keys")

        tryCompare(overviewOf(header), "opened", true)
        overviewOf(header).close()
    }

    function test_english() {
        const header = make()
        header.texts = en
        const overview = overviewOf(header)

        compare(overview.title, "Keyboard shortcuts")
        compare(findChild(header, "helpMenu").text, "Help")
        verify(overview.entries.some(e => e.keys === "Ctrl+K"))
        compare(overview.entries.find(e => e.id === "edit.redo").keys, "Ctrl+Shift+Z")
    }
}
