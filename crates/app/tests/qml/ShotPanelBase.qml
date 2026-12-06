import QtQuick
import QtTest
import Kante
import "../../qml"

// The fixture of the ShotPanel tests (tst_shotpanel.qml, tst_shotpanelshots.qml): the panel (the
// shots, `make`) and the fields of the selected shot beside it (D-71, `makeFields`) on a fake
// controller that records what it is sent.
TestCase {
    id: tc
    // The ids of this file, for the tests that build on it.
    readonly property alias fake: fake
    readonly property alias panelComponent: panelComponent
    readonly property alias fieldsComponent: fieldsComponent
    name: "ShotPanel"
    width: 480
    height: 700
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property string tracksJson: JSON.stringify([
            { kind: "cut", id: "cut", name: "Cut" },
            { kind: "camera", id: "a", name: "A" },
            { kind: "camera", id: "b", name: "B" },
            { kind: "figure", id: "elisabeth", name: "Elisabeth" },
            { kind: "figure", id: "burgvogt", name: "Burgvogt" }
        ])
        property string choicesJson: JSON.stringify({ size: ["extreme-wide", "wide", "medium-wide", "cowboy", "medium", "medium-close", "close-up", "extreme-close-up"], angle: ["eye-level", "high", "low", "birds-eye", "worms-eye", "dutch"], movement: ["static", "pan", "tilt", "dolly", "crane", "handheld", "gimbal", "zoom"], axis: { a: "elisabeth", b: "burgvogt", own: false } })
        property var choices: []
        property var calls: []
        property var follows: []
        property var axisCalls: []
        property bool accept: true
        property var shotCalls: []
        property bool loaded: true
        property string projectJson: "{}"

        property bool allowed: true
        function canAddShot() {
            return allowed
        }
        function addShotNamed(shortName, description) {
            shotCalls.push(["addNamed", shortName, description])
            return accept
        }
        function copyShot(id) {
            shotCalls.push(["copy", id])
            return accept
        }
        function versionShot(id) {
            shotCalls.push(["version", id])
            return accept
        }
        function renumberShots() {
            shotCalls.push(["renumber"])
            return accept
        }
        function deleteShot(id) {
            shotCalls.push(["delete", id])
            return accept
        }
        function setAxis(a, b) {
            axisCalls.push([a, b])
            return accept
        }
        function setFollow(camera, figure) {
            follows.push([camera, figure])
            return accept
        }
        function setupChoices(id) {
            return JSON.stringify(choices)
        }
        function editShot(id, field, value) {
            calls.push([id, field, value])
            return accept
        }
        function setShotImage(id, path) {
            imageCalls.push([id, path])
            return accept
        }
        property var imageCalls: []
        property var stillCalls: []
        function shotStill(id) {
            stillCalls.push(id)
            return accept
        }
    }

    TestTexts { id: catalogue }

    function row(own, follows) {
        return {
            follows: follows === undefined ? "" : follows,
            id: "s12-3", number: "12.3", camera: "b", camera_label: "B", size: "medium", angle: "eye-level",
            movement: "static", lens_mm: own === null ? 50 : own, own_lens_mm: own, lens_to_mm: null, lens_from_marks: false,
            description: "", props: "", gear: "", crew: "", note: "", axis_jump: false, axis_against: ""
        }
    }

    Component {
        id: panelComponent
        ShotPanel {
            width: 480
            height: 700
            texts: catalogue
            controller: fake
        }
    }

    Component {
        id: fieldsComponent
        ShotFields {
            width: 480
            height: 700
            texts: catalogue
            controller: fake
        }
    }

    function reset() {
        fake.calls = []
        fake.projectJson = "{}"
        fake.follows = []
        fake.axisCalls = []
        fake.shotCalls = []
        fake.accept = true
    }

    function shotOf(own, follows, hint) {
        return Object.assign(row(own, follows), { movement_hint: hint || "" })
    }

    // The panel with a selected shot.
    function make(own, follows, hint) {
        reset()
        const panel = createTemporaryObject(panelComponent, tc, { shot: shotOf(own, follows, hint) })
        verify(panel)
        return panel
    }

    // The fields of a selected shot.
    function makeFields(own, follows, hint) {
        reset()
        const fields = createTemporaryObject(fieldsComponent, tc, { shot: shotOf(own, follows, hint) })
        verify(fields)
        return fields
    }

    // Typing keeps the text binding alive, unlike `field.text = ...`.
    function type(field, text) {
        field.remove(0, field.length)
        field.insert(0, text)
    }

    function field(panel, name) {
        const item = findChild(panel, name)
        verify(item, name)
        return item
    }
}
