import QtQuick
import QtQuick.Controls as QQC2
import QtTest
import Kante
import "../../qml"

// Scrolling the shot table: its rows scroll with a bar that stays in view however wide the
// columns are, and a wheel past the last row moves nothing else.
ShotListCase {
    id: tc
    name: "ShotScroll"

    // Forty shots: more rows than the table shows.
    readonly property var many: Array.from({ length: 40 }, (_, i) =>
        row("m" + i, "12." + (i + 1), "a", "A", "wide", "static", 35, 2.39, 1, i, i + 1))

    Component {
        id: longTable
        ShotTable {
            width: 400
            height: 300
            texts: de
            controller: fake
            shots: tc.many
            surfaceSource: Qt.resolvedUrl("StubSurface.qml")
        }
    }


    function test_the_rows_bar_stays_in_view() {
        const table = createTemporaryObject(longTable, tc)
        waitForRendering(table)
        const bar = findChild(table, "shotRowsBar")

        verify(bar, "the rows have a vertical bar")
        verify(bar.size < 1, "the rows scroll")
        const right = bar.mapToItem(table, bar.width, 0).x
        verify(right <= table.width + 0.5, "the bar ends at " + right + ", the table at " + table.width)
    }

    function test_a_wheel_past_the_end_moves_nothing_else() {
        const table = createTemporaryObject(longTable, tc)
        waitForRendering(table)
        const list = findChild(table, "shotRows")
        const outer = []
        for (let p = list.parent; p && p !== tc; p = p.parent) {
            if (p.contentX !== undefined) {
                outer.push(p)
            }
        }
        const before = outer.map(f => [f.contentX, f.contentY])

        // A wheel step at a time, as a hand turns it, until the rows reach their end; how many
        // steps that takes depends on the machine's speed (the last ones flick).
        for (let i = 0; i < 80 && !list.atYEnd; ++i) {
            mouseWheel(table, 200, 200, 0, -120)
            wait(10)
        }
        tryVerify(() => list.atYEnd, 5000, "the rows reached their end")

        // Then more steps past the end: they move nothing else, either way.
        for (let i = 0; i < 20; ++i) {
            mouseWheel(table, 200, 200, 0, -120)
            wait(10)
        }
        wait(300)
        outer.forEach((f, i) => {
            compare(f.contentX, before[i][0], "a wheel moved " + f + " sideways")
            compare(f.contentY, before[i][1], "a wheel moved " + f + " up or down")
        })
    }
}
