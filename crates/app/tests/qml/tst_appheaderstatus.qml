import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import "../../qml"

// The header's status line (Q3-10): a written file shows as "name in folder" with the folder cut
// in the middle, and the whole path as tooltip and accessible description.
TestCase {
    id: tc
    name: "AppHeaderStatus"
    width: 1000
    height: 600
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
        fake.title = "Wartburg"
        fake.sceneId = "s12"
        fake.status = ""
        fake.statusPath = ""
        fake.dirty = false
        fake.calls = []
        fake.plan = "plan-a"
        fake.projectJson = JSON.stringify({ scenes: fake.scenes, plans: fake.plans, plan: fake.plan })
    }

    function make() {
        const header = createTemporaryObject(headerComponent, tc)
        verify(header)
        return header
    }

    // A written file shows as "name in folder", the folder cut in the middle where the
    // line is short; the whole path is the tooltip and the accessible description.
    function test_a_saved_file_elides_its_folder_in_the_middle() {
        const header = make()
        const dir = "/home/arian/Hacking/eigene/klappe/filme/der-lange-name/plaene/szene-zwoelf"
        header.width = 1000
        fake.status = "PDF gespeichert: szene-12.pdf in " + dir
        fake.statusPath = dir + "/szene-12.pdf"
        const status = findChild(header, "status")

        verify(status.text.startsWith("PDF gespeichert: szene-12.pdf in /home"), status.text)
        verify(status.text.includes("…"), status.text)
        verify(status.text.endsWith("szene-zwoelf"), status.text)
        verify(!status.truncated)
        compare(status.QQC2.ToolTip.text, fake.statusPath)
        compare(status.Accessible.description, fake.statusPath)
        for (const name of ["fileMenu", "exportMenu", "viewMenu", "helpMenu", "undo", "redo", "paletteButton", "planMenu"]) {
            const item = findChild(header, name)
            verify(item.x >= 0 && item.x + item.width <= header.width, name + " is cut")
        }

        mouseMove(status, status.width / 2, status.height / 2)
        tryVerify(() => status.QQC2.ToolTip.visible)
    }

    // A path that fits stays whole, and still has its tooltip.
    function test_a_short_folder_stays_whole() {
        const header = make()
        fake.status = "PDF gespeichert: a.pdf in /tmp/x"
        fake.statusPath = "/tmp/x/a.pdf"
        const status = findChild(header, "status")

        compare(status.text, fake.status)
        compare(status.QQC2.ToolTip.text, fake.statusPath)
    }
}
