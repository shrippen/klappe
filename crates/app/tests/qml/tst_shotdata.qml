import QtQuick
import QtTest
import "../../qml/ShotData.js" as ShotData

// ShotData: the shot list parsed once per change; no text is the empty list.
TestCase {
    name: "ShotData"

    function test_no_text_is_no_shots() {
        compare(ShotData.of("").length, 0)
        compare(ShotData.ofShooting("").length, 0)
        verify(ShotData.of("") === ShotData.of(""), "one value for no project")
    }

    function test_the_same_text_is_parsed_once() {
        const text = JSON.stringify([{ id: "s1" }])
        const first = ShotData.of(text)

        compare(first[0].id, "s1")
        verify(ShotData.of(text) === first, "the same text gives the same value")
        verify(ShotData.of(JSON.stringify([])) !== first)
    }

    // The two orders alternate in one window: neither pushes the other out.
    function test_the_orders_keep_their_own_value() {
        const cut = JSON.stringify([{ id: "s1" }, { id: "s2" }])
        const shooting = JSON.stringify([{ id: "s2" }, { id: "s1" }])
        const first = ShotData.of(cut)
        const second = ShotData.ofShooting(shooting)

        verify(ShotData.of(cut) === first)
        verify(ShotData.ofShooting(shooting) === second)
        compare(second[0].id, "s2")
    }
}
