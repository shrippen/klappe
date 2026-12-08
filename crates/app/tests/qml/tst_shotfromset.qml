import QtQuick
import QtTest
import "../../qml"

// ShotFromSet (E-20): what the set recorded for the shot, and the button that takes a point
// the set says is done over.
TestCase {
    id: tc
    name: "ShotFromSet"
    width: 480
    height: 400
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property string fromSetJson: ""
        property var taken: []

        function takeSetDone(shot, point) {
            taken.push([shot, point])
            return true
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    readonly property var recorded: ({
        present: true,
        shots: [{ shot_id: "s12-3", takes: 3, days: 2, last_slate: "12/4 T3", last_time: "2026-12-08 14:20", hdri: true, splats: ["S1", "S2"] }],
        days: [],
        suggestions: [
            { shot_id: "s12-3", point: "clean-plate", name: "Clean Plate" },
            { shot_id: "other", point: "hdri", name: "HDRI" }
        ],
        faults: []
    })

    Component {
        id: blockComponent
        ShotFromSet {
            width: 480
            texts: de
            controller: fake
            shot: ({ id: "s12-3" })
        }
    }

    function make(view, texts) {
        fake.taken = []
        fake.fromSetJson = view ? JSON.stringify(view) : ""
        const block = createTemporaryObject(blockComponent, tc, { texts: texts || de })
        verify(block)
        return block
    }

    function test_without_set_data_nothing_shows() {
        const block = make(null)

        verify(!block.visible)
    }

    function test_a_shot_the_set_did_not_record_shows_nothing() {
        const view = JSON.parse(JSON.stringify(recorded))
        view.shots = []
        view.suggestions = []

        verify(!make(view).visible)
    }

    function test_the_numbers_show() {
        const block = make(recorded)

        verify(block.visible)
        compare(findChild(block, "fromSetCounts").text, "3 Takes an 2 Drehtagen")
        compare(findChild(block, "fromSetLast").text, "Letzter Take: 12/4 T3, 2026-12-08 14:20")
        verify(findChild(block, "fromSetHdri").visible)
        compare(findChild(block, "fromSetSplats").text, "Splats: S1, S2")
    }

    function test_the_texts_follow_the_language() {
        const block = make(recorded, en)

        compare(findChild(block, "fromSetCounts").text, "3 takes on 2 shooting days")
        compare(findChild(block, "fromSetTake").text, "Take over as done")
    }

    function test_only_the_shots_own_suggestions_have_a_button() {
        const block = make(recorded)

        verify(findChild(block, "fromSetDone_clean-plate"))
        compare(findChild(block, "fromSetDone_hdri"), null)
    }

    function test_the_button_takes_the_point_over() {
        const block = make(recorded)

        findChild(block, "fromSetTake").clicked()

        compare(fake.taken.length, 1)
        compare(fake.taken[0].join("/"), "s12-3/clean-plate")
    }
}
