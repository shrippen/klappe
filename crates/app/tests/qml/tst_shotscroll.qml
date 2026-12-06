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
        wait(300)

        verify(list.atYEnd, "the rows reached their end")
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

    // With a shot selected the card stands beside the panel (D-71); a wheel over the table past its
    // last row leaves the card where it is.
    function test_a_wheel_past_the_end_leaves_the_card() {
        fake.shotsJson = JSON.stringify(tc.many)
        const panel = make("table", "cut", "s1")
        panel.shot = tc.many[0]
        const fields = createTemporaryObject(fieldsComponent, tc, { shot: tc.many[0], x: panel.width })
        waitForRendering(panel)
        const table = part(panel, "shotTable")
        const card = part(fields, "shotDetails")
        const at = table.mapToItem(panel, table.width / 2, table.height / 2)

        for (let i = 0; i < 120; ++i) {
            mouseWheel(panel, at.x, at.y, 0, -120)
            wait(10)
        }
        wait(300)

        const list = findChild(table, "shotRows")
        verify(list.atYEnd, "the rows reached their end")
        compare(card.contentItem.contentY, 0, "the wheel scrolled the card")
        compare(panel.view, "table")
        fake.shotsJson = JSON.stringify(tc.rows)
    }
}
