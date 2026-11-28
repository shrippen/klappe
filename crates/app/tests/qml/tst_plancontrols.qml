import QtQuick
import QtTest
import "../../qml"

// PlanControls (D-48): the scale bar, the zoom cluster, the grid and snapping, over the plan.
TestCase {
    id: tc
    name: "PlanControls"
    width: 900
    height: 400
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property bool snappingOn: true
        property string gridName: "cm25"
        property var snaps: []
        property var grids: []
        property string choicesJson: JSON.stringify({
            grid: [{ id: "cm5", step_m: 0.05 }, { id: "cm25", step_m: 0.25 }, { id: "m1", step_m: 1 }]
        })

        function setSnapping(on) { snaps.push(on) }
        function setGrid(name) { grids.push(name) }
    }

    QtObject {
        id: lockFake
        property string choicesJson: JSON.stringify({ layer: ["set", "figures"] })
        property string locksJson: JSON.stringify({ set: true, figures: true })
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: controlsComponent
        PlanControls {
            width: 900
            height: 400
            texts: de
            controller: fake
            zoom: 87
            property var asked: []
            property var shown: []
            property var lengths: []
            onZoomRequested: how => asked.push(how)
            onGridToggled: on => shown.push(on)
            onLengthsToggled: on => lengths.push(on)
        }
    }

    function init() {
        fake.snaps = []
        fake.grids = []
        fake.snappingOn = true
        fake.gridName = "cm25"
    }

    function test_the_scale_bar_is_at_the_bottom_left() {
        const c = createTemporaryObject(controlsComponent, tc)
        const bar = findChild(c, "scaleBar")

        verify(bar.visible)
        compare(bar.pixelsPerUnit, 87)
        compare(bar.label, "1 m")
        verify(bar.x < c.width / 2)
        verify(bar.y + bar.height <= c.height)
        verify(bar.y > c.height / 2)
    }

    function test_the_cluster_is_at_the_bottom_right() {
        const c = createTemporaryObject(controlsComponent, tc)
        const cluster = findChild(c, "zoomCluster")

        verify(cluster.x + cluster.width > c.width - 2 * c.margin)
        verify(cluster.x + cluster.width <= c.width + 0.5)
        verify(cluster.y + cluster.height <= c.height + 0.5)
        compare(c.band, Math.max(findChild(c, "scaleBar").implicitHeight, cluster.implicitHeight) + 2 * c.margin)
    }

    function test_zoom_buttons_and_the_value_ask_for_zoom() {
        const c = createTemporaryObject(controlsComponent, tc)

        mouseClick(findChild(c, "zoomInButton"))
        mouseClick(findChild(c, "zoomOutButton"))
        mouseClick(findChild(c, "zoomValue"))

        compare(c.asked, ["in", "out", "fit"])
    }

    // 100 % is `basePxPerM`.
    function test_the_zoom_shows_in_per_cent() {
        const c = createTemporaryObject(controlsComponent, tc)

        c.zoom = c.basePxPerM * 0.87
        compare(findChild(c, "zoomValue").text, "87 %")
        c.zoom = c.basePxPerM
        compare(findChild(c, "zoomValue").text, "100 %")
    }

    function test_the_grid_toggle_tells_the_window() {
        const c = createTemporaryObject(controlsComponent, tc)
        const toggle = findChild(c, "gridToggle")

        verify(toggle.checked)
        toggle.toggle()
        toggle.toggled()

        compare(c.shown, [false])
    }

    // LH-14: the grid box lists the spacings, shows the current one and tells the controller.
    function test_grid_box_lists_and_sets_the_spacing() {
        const c = createTemporaryObject(controlsComponent, tc)
        const box = findChild(c, "gridBox")

        compare(box.count, 3)
        compare(box.currentIndex, 1)
        compare(box.textAt(0), "5 cm")
        compare(box.textAt(2), "1 m")

        box.currentIndex = 2
        box.activated(2)

        compare(fake.grids, ["m1"])
    }

    function test_snapping_switch_tells_the_controller() {
        const c = createTemporaryObject(controlsComponent, tc)
        const button = findChild(c, "snapButton")

        verify(button.checked)
        button.toggle()
        button.toggled()

        compare(fake.snaps, [false])
    }

    // D-48: outside the build mode the wall lengths are a switch, off at first; building shows them
    // always, so the switch stands on and cannot be turned off.
    function test_the_measures_switch_follows_the_mode() {
        const c = createTemporaryObject(controlsComponent, tc)
        const toggle = findChild(c, "lengthsToggle")

        verify(!toggle.checked)
        verify(toggle.enabled)
        toggle.toggle()
        toggle.toggled()
        compare(c.lengths, [true])

        c.lengthsShown = true
        verify(toggle.checked)

        c.lengthsShown = false
        c.lengthsLocked = true
        verify(toggle.checked, "building shows them always")
        verify(!toggle.enabled)
    }

    // A screen reader hears what the percentage does.
    function test_the_percentage_says_it_fits_the_plan() {
        const c = createTemporaryObject(controlsComponent, tc)

        compare(findChild(c, "zoomValue").Accessible.description, "Plan einpassen")
    }

    // D-50: the lock badges stand in rows within `maxWidth`; one wider than that shortens its name.
    function test_lock_badges_wrap_and_shorten_within_their_width() {
        const locks = createTemporaryObject(locksComponent, tc, { maxWidth: 400 })
        tryVerify(() => findChild(locks, "lockBadge_figures") !== null)
        const one = findChild(locks, "lockBadge_set")
        const two = findChild(locks, "lockBadge_figures")
        waitForRendering(locks)

        compare(one.y, two.y, "side by side while they fit")
        verify(one.width + two.width <= 400)

        locks.maxWidth = one.implicitWidth + 4
        waitForRendering(locks)
        verify(two.y > one.y, "the second wraps")

        locks.maxWidth = 60
        waitForRendering(locks)
        compare(one.width, 60)
        verify(findChild(locks, "lockBadgeButton_set").width < findChild(locks, "lockBadgeButton_set").implicitWidth, "the name is shortened")
    }

    Component {
        id: locksComponent
        PlanLocks {
            texts: de
            controller: lockFake
        }
    }
}
