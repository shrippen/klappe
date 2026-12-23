import QtQuick
import QtTest
import "../../qml/Kante"
import "../../qml"

// K-43: paging through 300 scenes that each have five strands and a stamp costs at most twice
// what a list of plain rows costs, as the scene list had them before. Both are measured in one
// run, so the limit does not depend on the machine. Moving a block of 100 scenes costs at most
// what making the list anew does (#678). Run by `make perf`.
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

    // `json` with the scenes `from` to `from + n` moved to `to`.
    function moved(json, from, n, to) {
        const project = JSON.parse(json)
        project.scenes.splice(to, 0, ...project.scenes.splice(from, n))
        return JSON.stringify(project)
    }

    // Milliseconds until the view shows what `change` did.
    function changeMs(view, change) {
        wait(20)
        const start = Date.now()
        change()
        view().forceLayout()
        return Date.now() - start
    }

    function test_moving_a_block_costs_no_more_than_a_new_list_data() {
        // The view shows the top of the list, where the rows change.
        return [{ tag: "block to the top", from: 150, to: 0 }, { tag: "block from the top", from: 0, to: 150 },
                { tag: "far block to the top", from: 200, to: 0 }]
    }

    function test_moving_a_block_costs_no_more_than_a_new_list(data) {
        const before = marked()
        const after = moved(before, data.from, 100, data.to)
        const controller = createTemporaryObject(fake, tc, { projectJson: before })
        const list = createTemporaryObject(listComponent, tc, { controller: controller })
        const view = findChild(list, "sceneRows")

        let move = Infinity
        let anew = Infinity
        for (let round = 0; round < rounds; round++) {
            controller.projectJson = before
            view.forceLayout()
            move = Math.min(move, changeMs(() => view, () => controller.projectJson = after))

            const other = createTemporaryObject(fake, tc, { projectJson: after })
            let fresh = null
            anew = Math.min(anew, changeMs(() => findChild(fresh, "sceneRows"),
                () => fresh = createTemporaryObject(listComponent, tc, { controller: other })))
            fresh.destroy()
        }

        console.log("perf scene list:", move, "ms to move 100 rows,", anew, "ms for a new list")
        verify(move <= anew, move + " ms against " + anew)
    }
}
