import QtQuick
import QtTest
import "../../qml/SelectionData.js" as SelectionData

// SelectionData: the selected element's description, empty unless the key and the kind agree.
TestCase {
    name: "SelectionData"

    QtObject {
        id: fake
        property string selectedKey: ""
        property int sessionRevision: 0
        property var answer: ({ kind: "wall", height: 2.5 })
        property int asked: 0
        function describe(key) {
            asked++
            return JSON.stringify(answer)
        }
    }

    function init() {
        fake.selectedKey = ""
        fake.asked = 0
    }

    function test_nothing_selected_asks_nothing() {
        compare(SelectionData.describe(fake).kind, undefined)
        compare(fake.asked, 0)
    }

    function test_a_key_of_its_kind_gives_the_description() {
        fake.selectedKey = "wall:3"
        compare(SelectionData.describe(fake).height, 2.5)
        compare(fake.asked, 1)
    }

    function test_a_key_of_another_kind_gives_nothing() {
        fake.selectedKey = "object:o1"
        compare(SelectionData.describe(fake).kind, undefined)
    }
}
