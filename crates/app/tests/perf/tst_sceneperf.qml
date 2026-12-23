import QtQuick
import QtTest
import "../../qml/Kante"
import "../../qml"

// K-43: paging through 300 scenes that each have five strands and a stamp costs at most twice
// what a list of plain rows costs, as the scene list had them before. Both are measured in one
// run, so the limit does not depend on the machine. Run by `make perf`.
TestCase {
    id: tc
    name: "ScenePerf"
    width: 420
    height: 700
    when: windowShown
    visible: true

    readonly property int count: 300
    readonly property int page: 10
    readonly property int rounds: 6
    readonly property real limit: 2

    QtObject {
        id: words
        function t(key) { return key }
    }

    Component {
        id: fake
        QtObject {
            property string sceneId: ""
            property string status: ""
            property string projectJson
            function selectScene(id) { return true }
        }
    }

    Component {
        id: listComponent
        SceneList {
            texts: words
            width: tc.width
            height: tc.height
        }
    }

    // One row per scene, number, heading and markers, each made when it comes into view.
    Component {
        id: plainComponent
        KanteListView {
            objectName: "plainRows"
            width: tc.width
            height: tc.height
            model: tc.count
            delegate: KanteListRow {
                required property int index
                width: ListView.view.rowWidth
                density: KanteListRow.Density.Compact
                leadingText: String(index + 1)
                text: "INT. SAAL " + index
                meta: "T P1 S2"
            }
        }
    }

    function marked() {
        const names = ["Liebe", "Erbe", "Der lange Schatten", "Verrat", "Heimkehr"]
        const strands = names.map((name, i) => ({ id: "s" + i, name: name, color: "red" }))
        const out = []
        for (let i = 0; i < count; i++) {
            out.push({ id: "s" + i, number: String(i + 1), heading: "INT. SAAL " + i, inBook: true, plans: 1,
                       shots: 2, length: "1 3/8", strands: strands, stamp: "PRÜFEN" })
        }
        return JSON.stringify({ scenes: out, strands: [] })
    }

    // Milliseconds to show ten rows more, the fastest of the rounds: the least disturbed one.
    function pageMs(view) {
        wait(100)

        let best = Infinity
        for (let round = 0; round < rounds; round++) {
            view.positionViewAtIndex(0, ListView.Beginning)
            view.forceLayout()
            const start = Date.now()
            for (let at = page; at < count; at += page) {
                view.positionViewAtIndex(at, ListView.Beginning)
                view.forceLayout()
                wait(0)
            }
            best = Math.min(best, (Date.now() - start) / (count / page - 1))
        }
        return best
    }

    function test_marks_cost_at_most_twice() {
        const rows = createTemporaryObject(plainComponent, tc)
        const plain = pageMs(rows)
        rows.destroy()
        const controller = createTemporaryObject(fake, tc, { projectJson: marked() })
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        const full = pageMs(findChild(list, "sceneRows"))

        console.log("perf scene list:", plain.toFixed(1), "ms plain,", full.toFixed(1), "ms marked, per ten rows")
        verify(full <= plain * limit, full.toFixed(1) + " ms against " + plain.toFixed(1))
    }
}
