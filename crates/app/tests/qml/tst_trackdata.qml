import QtQuick
import QtTest
import "../../qml/TrackData.js" as TrackData

// TrackData: the tracks parsed once per change; no text is the empty list.
TestCase {
    name: "TrackData"

    function test_no_text_is_no_tracks() {
        compare(TrackData.of("").length, 0)
        verify(TrackData.of("") === TrackData.of(""), "one value for no project")
    }

    function test_the_same_text_is_parsed_once() {
        const text = JSON.stringify([{ id: "a", kind: "camera" }])
        const first = TrackData.of(text)

        compare(first[0].kind, "camera")
        verify(TrackData.of(text) === first, "the same text gives the same value")
        verify(TrackData.of(JSON.stringify([])) !== first)
    }
}
