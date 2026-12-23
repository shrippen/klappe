import QtQuick
import QtTest
import "../../qml"

// K-43: strand bars and stamps in the scene list and on the strips, the filter, the scene's menu
// and the dialog that manages the strands.
TestCase {
    id: tc
    name: "Strands"
    width: 600
    height: 700
    when: windowShown
    visible: true

    readonly property var love: ({ id: "l", name: "Liebe", color: "red" })
    readonly property var heirs: ({ id: "e", name: "Erbe", color: "blue" })
    readonly property var all: [love, heirs]
        .concat(["drei", "vier", "fünf"].map((name, i) => ({ id: "x" + i, name: name, color: "green" })))

    readonly property string fixture: JSON.stringify({
        scenes: [
            { id: "a", number: "1", heading: "INT. SAAL", inBook: true, plans: 0, shots: 0,
              strands: [love], stamp: "NEU" },
            { id: "b", number: "2", heading: "EXT. HOF", inBook: true, plans: 0, shots: 0,
              strands: all, stamp: "" }
        ],
        strands: [{ id: "l", name: "Liebe", color: "red", scenes: 2 },
                  { id: "e", name: "Erbe", color: "blue", scenes: 1 }]
    })

    QtObject {
        id: fake
        property string sceneId: "a"
        property string status: ""
        property string projectJson: tc.fixture
        property var edits: []
        property bool refuse: false
        function selectScene(id) { return true }
        function clearStatus() { status = "" }
        function editStrand(json) {
            if (refuse) {
                status = "vergeben"
                return false
            }
            edits.push(JSON.parse(json))
            return true
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: listComponent
        SceneList {
            texts: de
            controller: fake
            width: tc.width
            height: tc.height
        }
    }

    Component {
        id: dialogComponent
        StrandDialog {
            texts: de
            controller: fake
            strands: JSON.parse(tc.fixture).strands
        }
    }

    Component {
        id: stripComponent
        ScheduleStrip {
            texts: de
            width: tc.width
            info: ({ kind: "scene", scene: "a", number: "1", place: "SAAL", cast: [], blocked: [],
                     strands: [tc.love], stamp: "NEU" })
        }
    }

    function init() {
        fake.edits = []
        fake.refuse = false
        fake.status = ""
    }

    function row(list, id) {
        const view = findChild(list, "sceneRows")
        tryVerify(() => findChild(view, "scene." + id) !== null)
        return findChild(view, "scene." + id)
    }

    function test_a_row_shows_bars_stamp_and_names() {
        const list = createTemporaryObject(listComponent, tc)

        verify(findChild(row(list, "a"), "strandBar.l") !== null)
        compare(findChild(row(list, "a"), "stamp.a").text, "NEU")
        compare(findChild(row(list, "a"), "strandTip").text, "Stränge: Liebe · Stempel: NEU")
        verify(row(list, "a").Accessible.description.includes("Stränge: Liebe"))
        // Four bars; the tooltip says the fifth as "+1", a screen reader every name.
        verify(findChild(row(list, "b"), "strandBar.x1") !== null)
        verify(findChild(row(list, "b"), "strandBar.x2") === null)
        verify(findChild(row(list, "b"), "strandTip").text.includes("+1: fünf"))
        verify(row(list, "b").Accessible.description.includes("Erbe, drei, vier, fünf"))
    }

    function test_the_filter_takes_a_strand_or_stamp() {
        const list = createTemporaryObject(listComponent, tc)
        const rows = findChild(list, "sceneRows")

        findChild(list, "sceneFilter").text = "erbe"
        compare(rows.count, 1)
        compare(row(list, "b").leadingText, "2")

        findChild(list, "sceneFilter").text = "neu"
        compare(rows.count, 1)
        compare(row(list, "a").leadingText, "1")
    }

    function test_the_menu_key_opens_the_menu_of_the_scene() {
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")

        row(list, "a").forceActiveFocus()
        keyClick(Qt.Key_F10, Qt.ShiftModifier)
        tryVerify(() => menu.opened)
        menu.close()
    }

    function test_the_menu_puts_and_takes_strands_and_stamps() {
        const list = createTemporaryObject(listComponent, tc)
        const menu = findChild(list, "sceneMarkMenu")
        mouseClick(row(list, "a"), 40, 5, Qt.RightButton)
        tryVerify(() => menu.opened)

        const liebe = findChild(list, "strand.l")
        verify(liebe.checked)
        liebe.triggered()
        findChild(list, "strand.e").triggered()
        findChild(list, "stamp.1").triggered()
        findChild(list, "stampNone").triggered()

        compare(fake.edits, [
            { RemoveSceneStrand: { scene: "a", strand: "l" } },
            { AddSceneStrand: { scene: "a", strand: "e" } },
            { SetStamp: { scene: "a", stamp: "KÜRZEN" } },
            { SetStamp: { scene: "a", stamp: "" } }
        ])
        menu.close()
    }

    function test_the_dialog_renames_orders_and_asks_before_deleting() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.open()
        tryVerify(() => dialog.opened)
        const first = findChild(dialog.contentItem, "strandRow_l")

        findChild(first, "strandDown").clicked()
        findChild(first, "strandColor").picked(4)
        findChild(first, "strandRemove").clicked()
        const question = findChild(dialog, "strandQuestion")
        tryVerify(() => question.opened)
        verify(findChild(question.contentItem, "strandQuestionText").text.includes("2 Szenen"))
        question.accept()

        compare(fake.edits, [
            { MoveStrand: { id: "l", index: 1 } },
            { EditStrand: { id: "l", name: "Liebe", color: "cyan" } },
            { RemoveStrand: { id: "l" } }
        ])
        dialog.close()
    }

    function test_a_refused_change_is_said_in_the_dialog() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        dialog.open()
        tryVerify(() => dialog.opened)
        fake.refuse = true

        const field = findChild(dialog.contentItem, "strandAddField")
        field.text = "Liebe"
        field.accepted()

        compare(findChild(dialog.contentItem, "strandError").text, "vergeben")
        compare(field.text, "Liebe")
        dialog.close()
    }

    function test_a_strip_shows_bars_and_stamp() {
        const strip = createTemporaryObject(stripComponent, tc)

        verify(findChild(strip, "strandBar.l") !== null)
        compare(findChild(strip, "stamp").text, "NEU")
        verify(strip.description.includes("Stränge: Liebe"))
    }
}
