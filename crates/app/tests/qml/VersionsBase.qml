import QtQuick
import QtTest
import Kante
import "../../qml"
import "ScriptStub.js" as Stub

// The fixture of the tests of the locked versions (tst_versions.qml, tst_versioncompare.qml):
// ScreenplayView on a fake controller that answers as the controller words it.
TestCase {
    id: tc
    // The ids of this file, for the tests that build on it.
    readonly property alias fake: fake
    width: 1000
    height: 700
    when: windowShown
    visible: true

    readonly property string book: "INT. SAAL - TAG\n\nSie kommt an.\n\nEXT. HOF - NACHT\n\nEs regnet.\n"
    readonly property var scenes: [
        { id: "s1", number: "1", heading: "INT. SAAL - TAG", inBook: true, plans: 0, shots: 0, line: 0 },
        { id: "s2", number: "2", heading: "EXT. HOF - NACHT", inBook: true, plans: 0, shots: 0, line: 4 }
    ]
    // What the session returns for the comparison: scene 1 changed, scene 2 moved only,
    // scene 3 gone, scene 4 new.
    readonly property var diff: [
        { number: "1", heading: "INT. SAAL - TAG", oldNumber: "1", oldHeading: "INT. SAAL - NACHT",
          status: "changed", place: "kept",
          headingText: "INT. SAAL - TAG", oldHeadingText: "INT. SAAL - NACHT", statusText: "geändert",
          lines: [{ change: "removed", line: 2, text: "Er kommt an.", group: 0 }, { change: "added", line: 2, text: "Sie kommt an.", group: 0 },
                  { change: "added", line: 3, text: "Sie setzt sich.", group: 0 }, { change: "added", line: 4, text: "Sie wartet.", group: 0 },
                  { change: "removed", line: 7, text: "Er geht.", group: 1 }, { change: "added", line: 9, text: "Sie geht.", group: 1 }] },
        { number: "2", heading: "EXT. HOF - NACHT", status: "same", place: "moved",
          headingText: "EXT. HOF - NACHT", oldHeadingText: "EXT. HOF - NACHT", statusText: "verschoben", lines: [] },
        { number: "3", heading: "INT. KELLER", status: "removed", place: "kept",
          headingText: "INT. KELLER", oldHeadingText: "INT. KELLER", statusText: "gestrichen",
          lines: [{ change: "removed", line: 0, text: "Dunkel.", group: 0 }] },
        { number: "4", heading: "INT. DACH", status: "new", place: "kept",
          headingText: "INT. DACH", oldHeadingText: "INT. DACH", statusText: "neu",
          lines: [{ change: "added", line: 7, text: "Wind.", group: 0 }] }
    ]

    QtObject {
        id: fake
        property string scriptText: tc.book
        property string sceneId: ""
        property string projectJson: JSON.stringify({ scenes: tc.scenes })
        property string status: ""
        property bool loaded: true
        property var versions: []
        property var revision: []
        property var calls: []
        property int revisions: 0
        property int layouts: 0
        function selectScene(id) { sceneId = id; return true }
        function editScript(text) { scriptText = text }
        function paginateScript() { layouts += 1 }
        function scriptBreaksJson() { return JSON.stringify({ pages: 1, breaks: [], scenes: [] }) }
        function scriptKinds(text) {
            return text.split("\n").map(l => l.startsWith("INT.") || l.startsWith("EXT.") ? "h" : "a").join("")
        }
        function scriptOutlineJson() { return "[]" }
        // The projection of the text: no emphasis, the shown text is the source (ScriptStub.js).
        function scriptShownJson(source) { return Stub.shown(source) }
        function scriptEditJson(source, change) { return Stub.edit(source, change) }
        function scriptReplaceJson(source, line, from, endLine, to, text) {
            return Stub.replace(source, line, from, endLine, to, text)
        }
        function scriptPrintJson() { return JSON.stringify({ fontPt: 12, ascentPt: 10, pages: [] }) }
        function enterStep(line, col, kind, below) { return JSON.stringify({ step: "break" }) }
        function tabStep(line, kind) { return "" }
        function typedCaps(text, at, pending) { return "" }
        function titleFields(text) { return JSON.stringify({ "Title": "", "Credit": "", "Author": "", "Source": "", "Draft date": "", "Contact": "" }) }
        function sameFigureName(a, b) { return a === b }
        function scriptSpeakers(text) { return "[]" }
        function searchKindList() { return "[]" }
        function findInScript(text, find, matching, speaker) { return "[]" }
        function clearStatus() { status = "" }
        function scriptLooks() {
            return JSON.stringify({ columns: 60, looks: {
                "h": { kind: "heading", x: 0, width: 60, align: "left" },
                "a": { kind: "action", x: 0, width: 60, align: "left" }
            }, letters: { blank: " ", heading: "h", action: "a" } })
        }

        // The colour after the last version's, as the session counts.
        readonly property var order: ["white", "blue", "pink", "yellow"]
        readonly property var names: ({ white: "Weiß", blue: "Blau", pink: "Rosa", yellow: "Gelb" })
        readonly property var markOf: ({ white: "*", blue: "**", pink: "+", yellow: "++" })
        function versionsJson() {
            const last = versions.length > 0 ? versions[versions.length - 1].color : ""
            const next = last === "" ? "" : order[(order.indexOf(last) + 1) % order.length]
            return JSON.stringify({ versions: versions,
                                    next: next === "" ? null : { color: next, colorName: names[next], mark: markOf[next] } })
        }
        function lockVersion(name) {
            calls.push("lock:" + name)
            if (name.trim() === "") {
                return "Eine Fassung braucht einen Namen."
            }
            if (versions.some(v => v.name.toLowerCase() === name.trim().toLowerCase())) {
                return "Eine Fassung „" + name.trim() + "“ gibt es schon."
            }
            const color = order[versions.length % order.length]
            versions = versions.concat([{ id: "v" + versions.length, name: name.trim(), date: "2026-11-25",
                                          color: color, colorName: names[color] }])
            projectJson = JSON.stringify({ scenes: tc.scenes, locked: versions.length })
            return ""
        }
        function removeVersion(id) {
            calls.push("remove:" + id)
            versions = versions.filter(v => v.id !== id)
            return true
        }
        function revisionJson() {
            revisions += 1
            return JSON.stringify(revision)
        }
        function compareJson(from, to) {
            calls.push("compare:" + from + ">" + to)
            return JSON.stringify(tc.diff)
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: viewComponent
        ScreenplayView {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
            debounceMs: 50
            layoutRestMs: 200
            toolsSource: Qt.resolvedUrl("StubTools.qml")
        }
    }

    function init() {
        fake.scriptText = tc.book
        fake.versions = []
        fake.revision = []
        fake.calls = []
        fake.revisions = 0
        fake.projectJson = JSON.stringify({ scenes: tc.scenes })
    }

    function lockedTwice() {
        fake.versions = [
            { id: "v0", name: "Drehfassung", date: "2026-11-20", color: "white", colorName: "Weiß" },
            { id: "v1", name: "Nachdreh", date: "2026-11-25", color: "blue", colorName: "Blau" }
        ]
    }

    function make() {
        const view = createTemporaryObject(viewComponent, tc)
        verify(view)
        return view
    }

    // A menu entry as the user chooses it: not a click, a theme with native menus takes none.
    function choose(menu, name) {
        const item = findChild(menu.menu.contentItem, name) || findChild(menu.menu, name)
        verify(item, name)
        verify(item.enabled, name)
        if (item.checkable) {
            item.toggle()
        }
        item.triggered()
    }

    // Every descendant of `parent` with that object name (findChild finds only the first).
    function allChildren(parent, name) {
        const found = []
        const walk = item => {
            for (const c of item.children) {
                if (c.objectName === name) {
                    found.push(c)
                }
                walk(c)
            }
        }
        walk(parent)
        return found
    }

    // The row of scene `at`: a list makes its rows when it lays out.
    function row(dialog, at) {
        tryVerify(() => findChild(dialog.rows, "compare." + at) !== null)
        return findChild(dialog.rows, "compare." + at)
    }

    function item(view, name) {
        return findChild(view.versionMenu.menu.contentItem, name) || findChild(view.versionMenu.menu, name)
    }
}
