import QtQuick
import QtTest
import "../../qml/ChoiceData.js" as ChoiceData

// ChoiceData: the choice lists parsed once per change; every list is there without a project.
TestCase {
    name: "ChoiceData"

    function test_no_project_has_every_list_empty() {
        const none = ChoiceData.of("")
        compare(none.layer.length, 0)
        compare(none.object.length, 0)
        compare(none.camera.lens_sets.length, 0)
        compare(none.axis, null)
        verify(ChoiceData.of("") === none, "one value for no project")
    }

    function test_text_is_parsed_once_per_change() {
        const text = JSON.stringify({ layer: ["set"] })
        const first = ChoiceData.of(text)
        compare(first.layer.length, 1)
        verify(ChoiceData.of(text) === first, "the same text gives the same value")
        verify(ChoiceData.of(JSON.stringify({ layer: [] })) !== first)
    }

    function test_a_missing_list_is_empty() {
        const partial = ChoiceData.of(JSON.stringify({ size: ["wide"] }))
        compare(partial.size.length, 1)
        compare(partial.angle.length, 0)
        compare(partial.grid.length, 0)
    }
}
