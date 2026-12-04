import QtQuick
import QtQuick.Controls as QQC2
import QtCore
import QtTest
import Kante
import "../../qml"

// The picture column of the shot table (NF-05): the storyboard picture or the camera's view, made
// one per tick and not while hidden; figures that do not fit become a count.
ShotListCase {
    id: tc
    name: "ShotThumbs"

    Component {
        id: viewedTable
        ShotTable {
            width: 700
            height: 300
            texts: de
            controller: viewer
            shots: tc.rows.map(r => Object.assign({}, r, { image_url: r.id === "s3" ? "file:///x.png" : "" }))
            surfaceSource: Qt.resolvedUrl("StubSurface.qml")
        }
    }

    QtObject {
        id: viewer
        property int editRevision: 0
        property var views: []
        property var times: []

        function shotImage(id, widthPx, paletteJson) {
            views.push(id)
            times.push(Date.now())
            return "view " + id
        }
    }

    // The picture column shows the storyboard picture, else the camera's view as the tile does.
    function test_the_picture_column_shows_the_picture_or_the_view() {
        viewer.views = []
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))

        const view = findChild(table, "shotThumbView")
        tryVerify(() => viewer.views.indexOf("s1") >= 0)
        verify(findChild(table, "shotThumb-s3").visible)
        compare(viewer.views.indexOf("s3"), -1)
        verify(findChild(table, "shotThumb-s1"))

        const before = viewer.views.length
        viewer.editRevision++

        tryVerify(() => viewer.views.length > before)
    }

    // NF-05: a hidden table paints nothing, however often the plan changes.
    function test_a_hidden_table_makes_no_views() {
        viewer.views = []
        const table = createTemporaryObject(viewedTable, tc, { visible: false })
        waitForRendering(findChild(table, "shotRows"))

        viewer.editRevision++
        wait(400)

        compare(viewer.views.length, 0)
    }

    // NF-05: one view per tick, not all rows in one pass.
    function test_one_view_is_made_per_tick() {
        viewer.views = []
        viewer.times = []
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))
        tryVerify(() => viewer.views.length >= 2, 5000)

        for (let i = 1; i < viewer.times.length; i++) {
            verify(viewer.times[i] - viewer.times[i - 1] >= table.interval - 20,
                   "views " + (i - 1) + " and " + i + " are " + (viewer.times[i] - viewer.times[i - 1]) + " ms apart")
        }
    }

    // Only the picture column has a picture: no other cell loads the storyboard image.
    function test_only_the_picture_column_has_a_thumb() {
        const table = createTemporaryObject(viewedTable, tc)
        waitForRendering(findChild(table, "shotRows"))

        const thumbs = []
        const walk = item => {
            if (item.objectName === "shotThumb-s3") { thumbs.push(item) }
            Array.from(item.children).forEach(walk)
            if (item.contentItem) { walk(item.contentItem) }
        }
        walk(table)

        verify(thumbs.length >= 1)
        compare(new Set(thumbs).size, 1)
    }

    // Figures that do not fit give way to a "+n" chip; no chip is cut.
    function test_figures_that_do_not_fit_become_a_count() {
        const names = ["Ilva", "Wärter", "Elisabeth", "Burgvogt", "Gast"]
        const shots = tc.rows.map(r => Object.assign({}, r, { figures: names.map(n => ({ name: n, color: "purple" })) }))
        const table = createTemporaryObject(viewedTable, tc, { shots: shots })
        waitForRendering(findChild(table, "shotRows"))

        const row = findChild(table, "figureChips-s1")
        tryVerify(() => row.width > 0 && findChild(row, "moreFigures").visible)
        const chips = row.children.filter(c => c.chipColor !== undefined && c.visible && c.objectName === "")
        const more = findChild(row, "moreFigures")
        verify(chips.length >= 1 && chips.length < names.length)
        compare(more.text, "+" + (names.length - chips.length))
        for (const chip of chips.concat([more])) {
            verify(chip.x + chip.width <= row.width + 0.5, chip.text + " ends at " + (chip.x + chip.width) + " of " + row.width)
        }
    }
}
