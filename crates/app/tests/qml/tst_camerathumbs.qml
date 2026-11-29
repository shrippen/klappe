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
            { id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "14.1" },
            { id: "b", x_m: 5000, y_m: 100, aspect: 1.5, label: "B", color: "blue", shot: "" }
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
        function mapFromModel(x, y) {
            return { x: x, y: y }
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

    function make() {
        fake.requests = []
        fake.sessionRevision = 0
        const thumbs = createTemporaryObject(thumbsComponent, tc)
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
        fake.spots = [{ id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "" }]
        const thumbs = make()

        compare(findChild(thumbs, "cameraHeader-a").text, "A")
    }

    function test_the_frame_has_the_colour_of_the_camera() {
        const thumbs = make()

        compare(findChild(thumbs, "cameraFrame-a").border.color, KanteStyle.labelColor("orange"))
    }

    function test_the_picture_clears_the_body_and_a_line_leads_to_it() {
        const thumbs = make()
        const a = findChild(thumbs, "cameraThumb-a")
        const body = { x: 100, y: 100 }

        // The body, its label and its tag lie within `reach` of its centre.
        const clear = a.x > body.x + a.reach || a.x + a.width < body.x - a.reach
                      || a.y + a.height < body.y - a.reach || a.y > body.y + a.reach
        verify(clear, "picture " + a.x + "," + a.y + " on the body")
        verify(findChild(thumbs, "cameraLeader-a").visible)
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
        fake.spots = [1, 2, 3, 4].map(n => ({ id: "c" + n, x_m: 50 * n, y_m: 100, aspect: 2, label: "C", color: "red", shot: "" }))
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
        fake.spots = [1, 2, 3, 4].map(n => ({ id: "c" + n, x_m: 50 * n, y_m: 100, aspect: 2, label: "C", color: "red", shot: "" }))
        const thumbs = make()

        for (let i = 0; i < 40; i++) {
            fake.sessionRevision++
            wait(40)
        }

        const painted = new Set(fake.requests.map(r => r[0]))
        compare(Array.from(painted).sort(), ["c1", "c2", "c3", "c4"])
    }

    function cleanup() {
        fake.spots = [
            { id: "a", x_m: 100, y_m: 100, aspect: 2, label: "A", color: "orange", shot: "14.1" },
            { id: "b", x_m: 5000, y_m: 100, aspect: 1.5, label: "B", color: "blue", shot: "" }
        ]
    }
}
