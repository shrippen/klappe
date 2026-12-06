import QtQuick
import QtTest
import Kante
import "../../qml"

// ShotPanel: what leaving or editing a field sends to the controller (review gui-r1).
ShotPanelBase {
    id: tc
    name: "ShotPanel"

    function test_leaving_the_lens_unchanged_edits_nothing() {
        const panel = makeFields(null)
        const lens = field(panel, "lensField")

        // Leaving a field fires editingFinished, whether or not the text changed.
        lens.editingFinished()

        compare(fake.calls.length, 0)
    }

    function test_a_shot_without_own_lens_shows_the_camera_lens_as_hint() {
        const lens = field(makeFields(null), "lensField")

        compare(lens.text, "")
        compare(lens.placeholderText, "50")
    }

    function test_marks_with_a_lens_make_the_field_read_only() {
        const panel = makeFields(40.5)
        panel.shot = Object.assign({}, panel.shot, { lens_mm: 35, lens_to_mm: 85, lens_from_marks: true })
        const lens = field(panel, "lensField")

        verify(lens.readOnly)
        compare(lens.text, "35–85 mm")
        verify(panel.lensMarked)

        panel.shot = Object.assign({}, panel.shot, { lens_to_mm: null })
        compare(lens.text, "35 mm")

        panel.shot = Object.assign({}, panel.shot, { lens_from_marks: false })
        verify(!lens.readOnly)
        compare(lens.text, "40,5")
    }

    function test_an_own_lens_is_the_text() {
        const lens = field(makeFields(40.5), "lensField")

        compare(lens.text, "40,5")
    }

    function test_a_changed_lens_is_sent() {
        const lens = field(makeFields(null), "lensField")

        type(lens, "85")
        lens.editingFinished()

        compare(fake.calls, [["s12-3", "lens", "85"]])
    }

    function test_a_refused_value_is_replaced_by_the_model_value() {
        const lens = field(makeFields(40.5), "lensField")
        fake.accept = false

        type(lens, "5000")
        lens.editingFinished()

        compare(fake.calls.length, 1)
        compare(lens.text, "40,5")
    }

    function test_the_effect_is_sent_as_the_vfx_effect_field() {
        const panel = makeFields(null)
        const effect = field(panel, "vfxEffectField")

        type(effect, "Glas ersetzen")
        effect.editingFinished()

        compare(fake.calls, [["s12-3", "vfx_effect", "Glas ersetzen"]])
    }

    function test_the_checklist_shows_the_projects_points() {
        const panel = makeFields(null)
        fake.projectJson = JSON.stringify({ vfx: [{ id: "hdri", name: "HDRI" }] })
        panel.shot = Object.assign({}, panel.shot, { vfx_effect: "Glas", vfx_needs: ["hdri"], vfx_done: [] })

        verify(findChild(findChild(panel, "vfxPoint_hdri"), "vfxNeed").checked)
    }

    function test_the_camera_chooser_lists_the_cameras() {
        const box = field(makeFields(null), "cameraBox")

        compare(box.model.length, 2)
        compare(box.currentIndex, 1)

        box.activated(0)

        compare(fake.calls, [["s12-3", "camera", "a"]])
    }

    function test_the_follow_chooser_lists_none_and_the_figures() {
        const box = field(makeFields(null, "burgvogt"), "followBox")

        compare(box.model.length, 3)
        compare(box.currentIndex, 2)
        compare(box.model[0], "keine")

        box.activated(1)

        compare(fake.follows, [["b", "elisabeth"]])
    }

    function test_choosing_none_lets_the_camera_go() {
        const box = field(makeFields(null, "burgvogt"), "followBox")

        box.activated(0)

        compare(fake.follows, [["b", ""]])
    }

    function test_an_uncoupled_camera_shows_none_and_the_same_choice_sends_nothing() {
        const box = field(makeFields(null), "followBox")

        compare(box.currentIndex, 0)

        box.activated(0)

        compare(fake.follows.length, 0)
    }

    // LH-40: the axis pair is chosen per end; the other end stays.
    function test_the_axis_choosers_show_the_pair() {
        const panel = makeFields(null)

        compare(field(panel, "axisBox_a").currentIndex, 0)
        compare(field(panel, "axisBox_b").currentIndex, 1)
    }

    function test_choosing_an_axis_end_sends_the_pair() {
        const panel = makeFields(null)

        field(panel, "axisBox_b").activated(0)

        compare(fake.axisCalls, [["elisabeth", "elisabeth"]])
    }

    function test_the_axis_button_resets_only_a_chosen_pair() {
        const panel = makeFields(null)
        const button = field(panel, "axisAuto")

        verify(!button.enabled)

        const choices = fake.choicesJson
        fake.choicesJson = JSON.stringify({ axis: { a: "burgvogt", b: "elisabeth", own: true } })
        verify(button.enabled)

        button.clicked()

        compare(fake.axisCalls, [["", ""]])

        fake.choicesJson = choices
    }

    // LH-41: the warning chip names the shots on the other side.
    function test_the_warning_names_the_other_shots() {
        const panel = makeFields(null)

        panel.shot = Object.assign({}, panel.shot, { axis_jump: true, axis_against: "12.1, 12.2" })
        const chip = findChild(panel, "axisChip")

        verify(chip.visible)
        compare(chip.toolTip, "Achsensprung gegen 12.1, 12.2")
    }

    // LH-33: a shot without a movement shows what the camera marks do, and a button takes it.
    function test_a_movement_hint_is_shown_and_taken() {
        const panel = makeFields(null, "", "crane")

        verify(field(panel, "movementHintRow").visible)
        compare(field(panel, "movementHint").text, "Aus den Kamera-Marks: Kran")

        field(panel, "movementTake").clicked()

        compare(fake.calls, [["s12-3", "movement", "crane"]])
    }

    // The movements come from the controller's lists, not from the panel.
    function test_the_movement_chooser_lists_what_the_controller_offers() {
        const box = field(makeFields(null), "movementBox")

        compare(box.count, 8)
        compare(box.currentText, "Statisch")

        box.activated(4)

        compare(fake.calls, [["s12-3", "movement", "crane"]])
    }

    function test_no_hint_no_row() {
        const panel = makeFields(null)

        verify(!field(panel, "movementHintRow").visible)
    }

    function test_the_perspective_chooser_lists_the_angles() {
        const box = field(makeFields(null), "angleBox")

        compare(box.count, 6)
        compare(box.currentIndex, 0)
        compare(box.currentText, "Normalsicht")

        box.activated(3)

        compare(fake.calls, [["s12-3", "angle", "birds-eye"]])
    }

    function test_the_current_perspective_is_not_sent_again() {
        const box = field(makeFields(null), "angleBox")

        box.activated(0)

        compare(fake.calls.length, 0)
    }

    readonly property var setupChoices: [
        { setup: 1, first_id: "s12-1", first_number: "12.1", camera_label: "A", lens_mm: 35 },
        { setup: 2, first_id: "s12-2", first_number: "12.2", camera_label: "B", lens_mm: 50 }
    ]

    function withSetup(panel, extra) {
        fake.choices = setupChoices
        panel.shot = Object.assign({}, panel.shot, { setup_of: "", setup_lost: false, setup: 1 }, extra)
        return field(panel, "setupBox")
    }

    // LH-77: "automatisch" plus the plan's setups; choosing one names its first shot.
    function test_the_setup_chooser_lists_auto_and_the_setups() {
        const box = withSetup(makeFields(null), {})

        compare(box.model.length, 3)
        compare(box.currentIndex, 0)
        compare(box.currentText, "automatisch")
        compare(box.textAt(2), "Setup 2 · B 50 mm (ab 12.2)")

        box.activated(2)

        compare(fake.calls, [["s12-3", "setup", "s12-2"]])
    }

    function test_choosing_automatic_clears_the_setup() {
        const panel = makeFields(null)
        const box = withSetup(panel, { setup_of: "s12-2", setup: 2 })

        compare(box.currentIndex, 2)
        box.activated(0)

        compare(fake.calls, [["s12-3", "setup", ""]])
    }

    function test_a_setup_whose_shot_is_gone_says_so() {
        const panel = makeFields(null)
        const box = withSetup(panel, {})
        const hint = field(panel, "setupHint")
        verify(!hint.visible)

        panel.shot = Object.assign({}, panel.shot, { setup_of: "s12-9", setup_lost: true })

        verify(hint.visible)
        compare(box.currentIndex, -1)
    }

    // A version has the camera of its base (LH-76): the chooser is off, the base's camera is the one to change.
    function test_the_camera_of_a_version_is_not_to_choose() {
        const panel = makeFields(null)
        const box = field(panel, "cameraBox")
        verify(box.enabled)

        panel.shot = Object.assign({}, panel.shot, { is_version: true })
        verify(!box.enabled)

        panel.shot = Object.assign({}, panel.shot, { is_version: false })
        verify(box.enabled)
    }

    function test_the_current_camera_is_not_sent_again() {
        const box = field(makeFields(null), "cameraBox")

        box.activated(1)

        compare(fake.calls.length, 0)
    }
}
