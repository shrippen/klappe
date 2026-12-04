import QtQuick
import QtTest
import "../../qml/LayerData.js" as LayerData

// LayerData: the layers' state parsed once per change; no text is the empty map.
TestCase {
    name: "LayerData"

    function test_no_text_is_no_state() {
        compare(Object.keys(LayerData.shown("")).length, 0)
        compare(Object.keys(LayerData.locks("")).length, 0)
        compare(Object.keys(LayerData.fades("")).length, 0)
        verify(LayerData.locks("") === LayerData.locks(""), "one value for no project")
    }

    function test_the_same_text_is_parsed_once() {
        const text = JSON.stringify({ set: true })
        const first = LayerData.locks(text)

        compare(first.set, true)
        verify(LayerData.locks(text) === first, "the same text gives the same value")
        verify(LayerData.locks(JSON.stringify({})) !== first)
    }

    // The three maps alternate in one window: none pushes another out.
    function test_the_maps_keep_their_own_value() {
        const shown = LayerData.shown(JSON.stringify({ notes: false }))
        const locks = LayerData.locks(JSON.stringify({ set: true }))
        const fades = LayerData.fades(JSON.stringify({ figures: "60" }))

        verify(LayerData.shown(JSON.stringify({ notes: false })) === shown)
        verify(LayerData.locks(JSON.stringify({ set: true })) === locks)
        verify(LayerData.fades(JSON.stringify({ figures: "60" })) === fades)
        compare(fades.figures, "60")
    }
}
