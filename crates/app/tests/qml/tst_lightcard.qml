import QtQuick
import QtTest
import QtQuick.Controls as QQC2
import "../../qml"
import "FieldLabels.js" as FieldLabels

// The lamp card (LH-50, LH-51): kind, library lamp, direction, beam, power and colour of the
// selected lamp.
TestCase {
    id: tc
    name: "LightCard"
    width: 800
    height: 300
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string planJson: "{}"
        property int sessionRevision: 0
        property string selectedKey: ""
        // Like the bridge's `describe`: reading it tells QML of no change.
        property var lamp: ({ temp: 5600, power: 200 })
        property bool fieldOk: true
        property var sets: []
        property string choicesJson: JSON.stringify({
            light: ["fresnel-650", "led-panel", "flag"],
            lightKind: ["fresnel", "led-panel", "flag"],
        })

        function describe(key) {
            const led = key === "light:led"
            const bounce = key === "light:bounce"
            return JSON.stringify({
                kind: "light", label: led ? "LED" : "L1",
                type: led ? "led-panel" : (bounce ? "reflector" : "fresnel"),
                facing: 330, beam: 22.5, temp: led ? lamp.temp : 3200, power: bounce ? 650 : lamp.power,
                tunable: led, gives_light: !bounce,
            })
        }
        function setLightField(field, value) {
            sets.push([field, value])
            if (field === "temp" || field === "power") {
                lamp[field] = Number(value)
            }
            // Like the bridge: every edit gives a new session revision. The plan changes only
            // with what it draws; the colour and the power it does not draw.
            sessionRevision++
            if (field !== "temp" && field !== "power") {
                planJson = JSON.stringify({ edits: sets.length })
            }
            return fieldOk
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: cardComponent
        LightCard {
            texts: de
            controller: fake
        }
    }

    function init() {
        fake.selectedKey = ""
        fake.planJson = "{}"
        fake.sessionRevision = 0
        fake.lamp = { temp: 5600, power: 200 }
        fake.sets = []
        fake.fieldOk = true
    }

    // Types `text` into `field` and leaves it (D-46): a changed value applies, as on Enter.
    function typeAndLeave(card, field, text) {
        field.forceActiveFocus()
        field.text = text
        card.forceActiveFocus()
    }

    function shown(key, texts) {
        fake.selectedKey = key
        const card = createTemporaryObject(cardComponent, tc, texts ? { texts: texts } : {})
        waitForRendering(card)
        return card
    }

    function test_only_a_selected_lamp_has_a_card() {
        const card = shown("")
        verify(!card.visible)

        fake.selectedKey = "camera:a"
        verify(!card.visible)

        fake.selectedKey = "light:l1"
        verify(card.visible)
    }

    // Q3-08: the direction field says what 0° is.
    function test_the_direction_field_says_where_zero_points() {
        const card = shown("light:l1")
        const box = findChild(card, "lightFacingField").parent

        compare(box.QQC2.ToolTip.text, "0° zeigt nach rechts, 90° nach unten (im Uhrzeigersinn)")
    }

    function test_the_fields_show_the_lamp_with_the_catalogues_separator() {
        const card = shown("light:l1")

        compare(findChild(card, "lightFacingField").text, "330")
        compare(findChild(card, "lightBeamField").text, "22,5")
        compare(findChild(card, "lightPowerField").text, "200")
        compare(findChild(card, "lightTempField").text, "3200")
        compare(findChild(card, "lightKindBox").currentText, "Stufenlinse")
    }

    function test_english_fields_have_points() {
        const card = shown("light:l1", en)

        compare(findChild(card, "lightBeamField").text, "22.5")
    }

    // Only an LED takes another colour; a tungsten lamp keeps its own.
    function test_only_an_led_has_a_colour_to_set() {
        verify(!findChild(shown("light:l1"), "lightTempField").enabled)
        verify(findChild(shown("light:led"), "lightTempField").enabled)
    }

    // A bounce or flag makes no light: no power to set.
    function test_a_passive_lamp_has_no_power_to_set() {
        verify(findChild(shown("light:l1"), "lightPowerField").enabled)
        verify(!findChild(shown("light:bounce"), "lightPowerField").enabled)
    }

    // A lamp that gives no light shows no power, whatever an old file still holds.
    function test_a_passive_lamp_shows_no_power() {
        compare(findChild(shown("light:bounce"), "lightPowerField").text, "")
        compare(findChild(shown("light:l1"), "lightPowerField").text, "200")
    }

    function test_choosing_a_kind_gives_its_name_to_the_controller() {
        const card = shown("light:l1")
        const box = findChild(card, "lightKindBox")

        box.currentIndex = 1
        box.activated(1)

        compare(fake.sets, [["kind", "led-panel"]])
    }

    function test_choosing_a_library_lamp_gives_its_id_to_the_controller() {
        const card = shown("light:l1")
        const box = findChild(card, "lightPresetBox")

        compare(box.count, 4)
        compare(box.textAt(1), "Stufenlinse 650 W")
        box.currentIndex = 2
        box.activated(2)

        compare(fake.sets, [["preset", "led-panel"]])
    }

    function test_the_pick_entry_sets_nothing() {
        const card = shown("light:l1")
        const box = findChild(card, "lightPresetBox")

        box.currentIndex = 0
        box.activated(0)

        compare(fake.sets, [])
    }

    function test_enter_sets_the_field_that_was_typed_in() {
        const card = shown("light:l1")
        const field = findChild(card, "lightBeamField")

        field.forceActiveFocus()
        field.text = "45"
        keyClick(Qt.Key_Return)

        compare(fake.sets, [["beam", "45"]])
        verify(!field.invalid)
    }

    // D-46: leaving a field sets that field alone; no button.
    function test_leaving_a_field_sets_only_that_field() {
        const card = shown("light:l1")

        tc.typeAndLeave(card, findChild(card, "lightFacingField"), "90")
        tc.typeAndLeave(card, findChild(card, "lightPowerField"), "1000")

        compare(fake.sets, [["facing", "90"], ["power", "1000"]])
        verify(!findChild(card, "lightApply"))
    }

    function test_leaving_a_field_twice_sends_nothing_new() {
        const card = shown("light:l1")
        const field = findChild(card, "lightBeamField")

        tc.typeAndLeave(card, field, "45")
        field.forceActiveFocus()
        card.forceActiveFocus()

        compare(fake.sets, [["beam", "45"]])
    }

    function test_a_refused_value_marks_the_field_until_typing() {
        const card = shown("light:l1")
        const field = findChild(card, "lightPowerField")
        fake.fieldOk = false

        tc.typeAndLeave(card, field, "-1")

        verify(field.invalid)
        verify(!findChild(card, "lightBeamField").invalid)
        field.text = "1"
        verify(!field.invalid)
    }

    // D-46: the head of the card names the lamp by its label.
    function test_the_head_is_the_lamps_label() {
        const card = shown("light:led")

        compare(card.title, "LED")
    }

    function test_the_fields_follow_the_lamp() {
        const card = shown("light:l1")
        compare(findChild(card, "lightTempField").text, "3200")

        fake.selectedKey = "light:led"

        compare(findChild(card, "lightTempField").text, "5600")
    }

    // The plan draws no colour: the card reads the lamp again after every edit, not only
    // after one that changes the plan (QA round 2).
    function test_a_new_colour_stays_in_the_field() {
        const card = shown("light:led")
        const field = findChild(card, "lightTempField")

        tc.typeAndLeave(card, field, "4000")

        compare(fake.sets, [["temp", "4000"]])
        compare(field.text, "4000")
    }

    function test_a_new_power_stays_in_the_field() {
        const card = shown("light:led")
        const field = findChild(card, "lightPowerField")

        tc.typeAndLeave(card, field, "300")

        compare(fake.sets, [["power", "300"]])
        compare(field.text, "300")
    }

    // Q2-03: each number field is named by a label above it, not by a placeholder that goes
    // with the first value; the label is also the accessible name.
    function test_every_number_field_has_a_visible_label() {
        const card = shown("light:led", de)
        const labels = FieldLabels.of(card)
        const names = {
            lightFacingField: "Richtung (°)",
            lightBeamField: "Abstrahlwinkel (°)",
            lightPowerField: "Leistung (W)",
            lightTempField: "Farbtemperatur (K)",
        }

        for (const objectName in names) {
            verify(labels.indexOf(names[objectName]) >= 0, names[objectName] + " in " + labels)
            compare(findChild(card, objectName).Accessible.name, names[objectName])
        }
    }
}
