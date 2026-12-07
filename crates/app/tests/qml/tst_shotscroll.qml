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

        // A wheel step at a time, as a hand turns it, well past the last row.
        for (let i = 0; i < 80; ++i) {
            mouseWheel(table, 200, 200, 0, -120)
            wait(10)
        }
        // The last steps still flick; a loaded machine (CI) takes longer than a fixed wait.
        tryVerify(() => list.atYEnd, 5000, "the rows reached their end")
        const flickables = []
        for (let p = list.parent; p && p !== tc; p = p.parent) {
            if (p.contentX !== undefined) {
                flickables.push(p)
            }
        }
        for (const f of flickables) {
            compare(f.contentX, 0, "a wheel moved " + f + " sideways")
        }
    }
}
