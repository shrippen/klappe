import QtQuick
import QtTest
import Kante
import "../../qml"

// CameraThumbs: a small picture with a header and a frame in the camera's colour beside each
// camera body in view (LH-113, D-59), made at the small width and not more often than the
// interval allows (NF-05).
TestCase {
    id: tc
    name: "CameraThumbs"
    width: 600
    height: 400
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property int sessionRevision: 0
        property var spots: [
            { id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "14.1", reach_m: 0.5 },
            { id: "b", x_m: 5000, y_m: 100, aspect: 1.5, label: "B", color: "blue", shot: "", reach_m: 0.5 }
        ]
        property var requests: []

        function cameraSpots() {
            return JSON.stringify(spots)
        }
        function cameraImageOf(id, widthPx, paletteJson) {
            requests.push([id, widthPx])
            return "image " + requests.length
        }
    }

    // The canvas as the plan has it: model metres to pixels.
    Item {
        id: fakeCanvas
        property real zoom: 1
        function mapFromModel(x, y) {
            return { x: x * zoom, y: y * zoom }
        }
    }

    TestTexts { id: catalogue }

    Component {
        id: thumbsComponent
        CameraThumbs {
            width: 600
            height: 400
            texts: catalogue
            controller: fake
            canvas: fakeCanvas
            surfaceSource: Qt.resolvedUrl("StubSurface.qml")
        }
    }

    function make(properties) {
        fake.requests = []
        fake.sessionRevision = 0
        const thumbs = createTemporaryObject(thumbsComponent, tc, properties)
        verify(thumbs)
        tryVerify(() => thumbs.ids.length > 0 && findChild(thumbs, "cameraThumb-" + thumbs.ids[0]) !== null)
        return thumbs
    }

    function test_a_camera_in_view_gets_a_picture_beside_its_body() {
        const thumbs = make()
        const a = findChild(thumbs, "cameraThumb-a")

        tryVerify(() => a.shownRound === thumbs.round)
        verify(a.visible)
        compare(a.width, thumbs.pictureWidth)
        compare(a.height, thumbs.headerHeight + thumbs.pictureWidth / 2)
        compare(fake.requests[0][0], "a")
        compare(fake.requests[0][1], Math.round(thumbs.pictureWidth * Screen.devicePixelRatio))
    }

    // The picture was a big grey square the owner took for a stray label (D-59).
    function test_the_picture_is_small() {
        const thumbs = make()

        verify(thumbs.pictureWidth <= KanteStyle.unit(72), "width " + thumbs.pictureWidth)
    }

    function test_the_header_names_the_camera_and_its_shot() {
        const thumbs = make()

        compare(findChild(thumbs, "cameraHeader-a").text, "A \u00b7 14.1")
    }

    function test_a_camera_without_a_shot_has_only_its_label() {
        fake.spots = [{ id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "", reach_m: 0.5 }]
        const thumbs = make()

        compare(findChild(thumbs, "cameraHeader-a").text, "A")
    }

    function test_the_frame_has_the_colour_of_the_camera() {
        const thumbs = make()

        compare(findChild(thumbs, "cameraFrame-a").border.color, KanteStyle.labelColor("orange"))
    }

    function overlaps(a, b) {
        return a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
    }

    // The plan sets the body's label on it, the VFX tag above its ring and the shot tag below its
    // body, both right of the body's middle (plan.rs, cameras.rs); the picture covers none of them
    // at any zoom (D-59).
    function test_the_picture_covers_no_body_label_or_tag_at_any_zoom() {
        const tagWidth = 70
        const tagHeight = 16
        const dropM = 0.15
        const riseM = 0.3

        for (const zoom of [23, 40, 80, 120, 183]) {
            fakeCanvas.zoom = zoom
            fake.spots = [{ id: "a", x_m: 300 / zoom, y_m: 300 / zoom, aspect: 2, label: "A", color: "orange",
                            shot: "14.1", reach_m: 0.5 }]
            const thumbs = make()
            const a = findChild(thumbs, "cameraThumb-a")
            const body = { x: 300, y: 300 }
            const reach = 0.5 * zoom
            const picture = { x: a.x, y: a.y, width: a.width, height: a.height }
            const body_ = { x: body.x - reach, y: body.y - reach, width: 2 * reach, height: 2 * reach }
            const vfx = { x: body.x, y: body.y - (0.5 + riseM) * zoom - tagHeight / 2, width: tagWidth, height: tagHeight }
            const shot = { x: body.x, y: body.y + (0.5 + dropM) * zoom - tagHeight / 2, width: tagWidth, height: tagHeight }

            verify(!overlaps(picture, body_), "zoom " + zoom + ": on the body")
            verify(!overlaps(picture, vfx), "zoom " + zoom + ": on the VFX tag")
            verify(!overlaps(picture, shot), "zoom " + zoom + ": on the shot tag")
        }
    }

    // The picture lies on the side the camera does not look at, so it covers none of the start
    // of the view cone (#437).
    function test_the_picture_lies_opposite_the_view() {
        for (const [facing, right, below] of [[0, false, false], [225, true, true], [180, true, false], [270, false, true]]) {
            fake.spots = [{ id: "a", x_m: 300, y_m: 200, facing_deg: facing, aspect: 2, label: "A", color: "orange",
                            shot: "14.1", reach_m: 0.5 }]
            const thumbs = make()
            const a = findChild(thumbs, "cameraThumb-a")

            compare(a.x > 300, right, facing + " deg: right of the body")
            compare(a.y > 200, below, facing + " deg: below the body")
        }
    }

    // Near an edge, or beside a floating column, the picture stays in the visible area (#437).
    function test_the_picture_stays_in_the_visible_area() {
        for (const [x, y, facing] of [[10, 200, 0], [300, 10, 0], [10, 10, 0], [210, 200, 0], [590, 390, 225]]) {
            fake.spots = [{ id: "a", x_m: x, y_m: y, facing_deg: facing, aspect: 2, label: "A", color: "orange",
                            shot: "14.1", reach_m: 0.5 }]
            const thumbs = make({ leftInset: x === 210 ? 200 : 0 })
            const a = findChild(thumbs, "cameraThumb-a")
            const at = "body " + x + "," + y + ": picture " + a.x + "," + a.y

            verify(a.visible, at)
            verify(a.x >= thumbs.leftInset && a.x + a.width <= thumbs.width, at)
            verify(a.y >= 0 && a.y + a.height <= thumbs.height, at)
            verify(!overlaps(a, { x: x - 10, y: y - 10, width: 20, height: 20 }), at + " on the body")
        }
    }

    // The body's label and tags stand clear of a picture on the right of it too.
    function test_a_picture_on_the_right_covers_no_tag_at_any_zoom() {
        for (const zoom of [23, 40, 80, 120]) {
            fakeCanvas.zoom = zoom
            fake.spots = [{ id: "a", x_m: 300 / zoom, y_m: 200 / zoom, facing_deg: 225, aspect: 2, label: "A",
                            color: "orange", shot: "14.1", reach_m: 0.5 }]
            const thumbs = make()
            const a = findChild(thumbs, "cameraThumb-a")
            const shot = { x: 300, y: 200 + (0.5 + 0.15) * zoom - 8, width: 70, height: 16 }

            verify(a.x > 300 && a.y > 200, "zoom " + zoom)
            verify(!overlaps(a, shot), "zoom " + zoom + ": on the shot tag")
        }
    }

    // The leader runs from the body's rim to the picture's corner.
    function test_the_leader_joins_the_body_s_rim_and_the_pictures_corner() {
        fakeCanvas.zoom = 80
        fake.spots = [{ id: "a", x_m: 300 / 80, y_m: 300 / 80, aspect: 2, label: "A", color: "orange",
                        shot: "14.1", reach_m: 0.5 }]
        const thumbs = make()
        const a = findChild(thumbs, "cameraThumb-a")
        const line = findChild(thumbs, "cameraLeader-a")
        const from = line.mapToItem(thumbs, 0, line.height / 2)
        const to = line.mapToItem(thumbs, line.width, line.height / 2)
        const rim = 0.5 * 80 * Math.SQRT1_2
        const ends = [from, to].sort((p, q) => Math.hypot(p.x - 300, p.y - 300) - Math.hypot(q.x - 300, q.y - 300))

        fuzzyCompare(Math.hypot(ends[0].x - 300, ends[0].y - 300), 0.5 * 80, 1.5)
        verify(Math.abs(Math.abs(ends[0].x - 300) - rim) < 1.5 && Math.abs(Math.abs(ends[0].y - 300) - rim) < 1.5)
        // The far end is the picture's corner nearest the body.
        const corner = { x: ends[1].x > 300 ? a.x : a.x + a.width, y: a.y + a.height }
        fuzzyCompare(ends[1].x, corner.x, 1.5)
        fuzzyCompare(ends[1].y, corner.y, 1.5)
    }

    function test_a_camera_out_of_view_is_not_painted() {
        const thumbs = make()
        const b = findChild(thumbs, "cameraThumb-b")

        verify(!b.visible)
        compare(fake.requests.filter(r => r[0] === "b").length, 0)
    }

    function test_a_burst_of_changes_makes_one_round() {
        const thumbs = make()
        tryVerify(() => findChild(thumbs, "cameraThumb-a").shownRound === thumbs.round)
        fake.requests = []

        for (let i = 0; i < 20; i++) {
            fake.sessionRevision++
        }

        wait(thumbs.interval * 3)
        compare(fake.requests.length, 1)
    }

    function test_hidden_pictures_ask_for_nothing() {
        const thumbs = make()
        thumbs.visible = false
        fake.requests = []

        fake.sessionRevision++
        wait(thumbs.interval * 3)

        compare(fake.requests.length, 0)
    }

    // NF-05: a round makes one picture per tick, not all at once, and keeps the items.
    function test_a_round_paints_one_camera_per_tick_and_keeps_the_items() {
        fake.spots = [1, 2, 3, 4].map(n => ({ id: "c" + n, x_m: 50 * n, y_m: 100, aspect: 2, label: "C", color: "red", shot: "", reach_m: 0.5 }))
        const thumbs = make()
        wait(thumbs.interval * 8)
        const first = findChild(thumbs, "cameraThumb-c1")
        fake.requests = []

        fake.sessionRevision++
        wait(thumbs.interval * 1.5)

        verify(fake.requests.length < 4, "all at once: " + fake.requests.length)
        tryVerify(() => fake.requests.length === 4)
        verify(findChild(thumbs, "cameraThumb-c1") === first, "the item was made again")
    }

    // Playback changes the picture every 40 ms: every camera still gets its turn.
    function test_every_camera_is_painted_while_changes_keep_coming() {
        fake.spots = [1, 2, 3, 4].map(n => ({ id: "c" + n, x_m: 50 * n, y_m: 100, aspect: 2, label: "C", color: "red", shot: "", reach_m: 0.5 }))
        const thumbs = make()

        for (let i = 0; i < 40; i++) {
            fake.sessionRevision++
            wait(40)
        }

        const painted = new Set(fake.requests.map(r => r[0]))
        compare(Array.from(painted).sort(), ["c1", "c2", "c3", "c4"])
    }

    function cleanup() {
        fakeCanvas.zoom = 1
        fake.spots = [
            { id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "14.1", reach_m: 0.5 },
            { id: "b", x_m: 5000, y_m: 100, aspect: 1.5, label: "B", color: "blue", shot: "", reach_m: 0.5 }
        ]
    }
}
