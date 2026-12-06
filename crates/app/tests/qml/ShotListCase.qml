import QtQuick
import QtQuick.Controls as QQC2
import QtCore
import QtTest
import Kante
import "../../qml"

// The ground of the shot area's tests (tst_shotlist.qml, tst_shotcells.qml, tst_shotthumbs.qml): three
// shots, a controller that notes what is sent, and the panel to make.
TestCase {
    id: tc
    width: 480
    height: 760
    visible: true
    when: windowShown

    // Cut order 12.1 (A, setup 1), 12.2 (B, setup 2), 12.3 (A, setup 1); shooting order groups the setups.
    readonly property var rows: [
        row("s1", "12.1", "a", "A", "wide", "static", 35, 2.39, 1, 0, 6),
        row("s2", "12.2", "b", "B", "close-up", "dolly", 85, 1.78, 2, 6, 12, true),
        row("s3", "12.3", "a", "A", "medium", "pan", 35, 2.39, 1, 12, 20)
    ]

    function row(id, number, camera, label, size, movement, lens, aspect, setup, from, to, jump) {
        return {
            id: id, number: number, camera: camera, camera_label: label, aspect: aspect, follows: "",
            size: size, angle: "eye-level", movement: movement, movement_hint: "", lens_mm: lens,
            lens_to_mm: null, lens_from_marks: false, own_lens_mm: null, from_s: from, to_s: to,
            short_name: "Kurz " + number, camera_color: camera === "a" ? "red" : "orange", image: "", image_url: "",
            description: "Szene " + number, props: "", gear: "", crew: "", note: "", axis_jump: jump === true, axis_against: jump === true ? "12.1, 12.3" : "", setup: setup,
            rig: movement === "dolly" ? "dolly" : "", figures: size === "wide" ? [] : [{ name: "Ilva", color: "purple" }, { name: "Wärter", color: "orange" }]
        }
    }

    QtObject {
        id: fake
        property string tracksJson: JSON.stringify([
            { kind: "camera", id: "a", name: "A" },
            { kind: "camera", id: "b", name: "B" }
        ])
        property string choicesJson: JSON.stringify({ size: ["extreme-wide", "wide", "medium-wide", "cowboy", "medium", "medium-close", "close-up", "extreme-close-up"], angle: ["eye-level", "high", "low", "birds-eye", "worms-eye", "dutch"], movement: ["static", "pan", "dolly"] })
        property string shotsJson: JSON.stringify(tc.rows)
        property string shotsShootingJson: JSON.stringify([tc.rows[0], tc.rows[2], tc.rows[1]])
        property bool loaded: true
        property bool accept: true
        property var calls: []
        property var selects: []

        function canAddShot() { return true }
        function addShotNamed(shortName, description) { return true }
        function copyShot() { return true }
        function deleteShot() { return true }
        function setupChoices() { return "[]" }
        function setFollow() { return true }
        function selectShot(id) { selects.push(id) }
        function editShot(id, field, value) {
            calls.push([id, field, value])
            return accept
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }
    property alias fake: fake
    property alias de: de
    property alias en: en
    property alias panelComponent: panelComponent

    Component {
        id: panelComponent
        ShotPanel {
            width: 480
            height: 760
            texts: de
            controller: fake
        }
    }

    function make(view, order, selected) {
        fake.calls = []
        fake.selects = []
        fake.accept = true
        const panel = createTemporaryObject(panelComponent, tc, {
            view: view, order: order || "cut", shot: selected ? rows.find(r => r.id === selected) : null
        })
        verify(panel)
        return panel
    }

    // The panel with the list shown although a shot is selected ("Zur Liste").
    function makeList(view, order, selected) {
        const panel = make(view, order, selected)
        panel.listAsked = true
        return panel
    }

    function part(panel, name) {
        const item = findChild(panel, name)
        verify(item, name)
        return item
    }

    function shoot(panel, name) {
        const dir = StandardPaths.writableLocation(StandardPaths.TempLocation).toString().replace("file://", "")
        grabImage(panel).save(dir + "/klappe-shots-" + name + ".png")
    }

    // The index of the column with `key`.
    function col(table, key) {
        return table.columns.findIndex(c => c.key === key)
    }

    function numbers(table) {
        return table.items.filter(i => !i.band).map(i => i.shot.number)
    }

    // Typing keeps the text binding alive, unlike `field.text = ...`.
    function type(field, text) {
        field.remove(0, field.length)
        field.insert(0, text)
    }
}
