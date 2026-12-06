import QtQuick
import QtTest
import Kante
import "../../qml"

// ShotPanel: the buttons and dialogs of the shot (new, copy, delete, the picture), the keys and
// the narrowing choosers (ShotPanelBase).
ShotPanelBase {
    id: tc
    name: "ShotPanelShots"

    function test_new_shot_works_without_a_selected_shot() {
        const panel = createTemporaryObject(panelComponent, tc, { shot: null })
        fake.shotCalls = []

        const button = field(panel, "newShotButton")
        verify(button.enabled)
        button.clicked()
        field(panel, "newShotDialog").accept()

        compare(fake.shotCalls, [["addNamed", "", ""]])
        verify(!field(panel, "copyShotButton").enabled)
        verify(!field(panel, "deleteShotButton").enabled)
    }

    function test_copy_sends_the_selected_shot() {
        const panel = make(null)

        field(panel, "copyShotButton").clicked()

        compare(fake.shotCalls, [["copy", "s12-3"]])
    }

    function test_version_and_renumber_send_their_calls() {
        const panel = make(null)

        field(panel, "versionShotButton").triggered()
        field(panel, "renumberShotsButton").triggered()

        compare(fake.shotCalls, [["version", "s12-3"], ["renumber"]])
    }

    function test_delete_asks_first_and_sends_only_when_confirmed() {
        const panel = make(null)
        const dialog = field(panel, "confirmDelete")

        field(panel, "deleteShotButton").clicked()

        verify(dialog.opened || dialog.visible)
        compare(fake.shotCalls.length, 0)

        dialog.reject()
        compare(fake.shotCalls.length, 0)

        field(panel, "deleteShotButton").clicked()
        dialog.accept()
        compare(fake.shotCalls, [["delete", "s12-3"]])
    }

    // The palette's commands (ShotCommands) ask the same dialogs; delete only with a shot.
    function test_the_palette_asks_the_dialogs_of_the_area() {
        const panel = make(null)
        const dialog = field(panel, "confirmDelete")

        panel.ask("delete")
        verify(dialog.opened || dialog.visible)
        dialog.reject()
        tryVerify(() => !dialog.visible)

        panel.ask("new")
        tryVerify(() => field(panel, "newShotDialog").opened)
        field(panel, "newShotDialog").reject()

        panel.shot = null
        panel.ask("delete")
        verify(!dialog.opened && !dialog.visible)
        compare(fake.shotCalls, [])
    }

    // Review of PR 29: S adds a shot, except while a field takes the letter.
    function test_s_asks_before_adding_a_shot() {
        const panel = make(null)

        keyClick(Qt.Key_S)

        compare(fake.shotCalls, [])
    }

    function test_s_in_a_field_adds_no_shot() {
        const panel = make(null)
        const number = field(createTemporaryObject(fieldsComponent, tc, { shot: panel.shot }), "numberField")
        number.forceActiveFocus()
        verify(number.activeFocus)

        keyClick(Qt.Key_S)

        compare(fake.shotCalls.length, 0)
    }

    // LH-110, Q3-07: a new shot asks for its short name and description first and exists
    // only after OK.
    function test_a_new_shot_opens_short_name_and_description() {
        const panel = make(null)
        const dialog = field(panel, "newShotDialog")
        verify(!dialog.opened)

        field(panel, "newShotButton").clicked()

        verify(dialog.opened)
        compare(fake.shotCalls, [])
        tryVerify(() => field(panel, "newShortName").activeFocus)
    }

    function test_enter_makes_the_shot_with_both_fields() {
        const panel = make(null)
        field(panel, "newShotButton").clicked()
        const dialog = field(panel, "newShotDialog")
        type(field(panel, "newShortName"), "Auftritt")
        type(field(panel, "newDescription"), "Sie betritt den Saal")

        field(panel, "newDescription").accepted()

        verify(!dialog.opened)
        // One call, so one undo step for the shot and its names.
        compare(fake.shotCalls, [["addNamed", "Auftritt", "Sie betritt den Saal"]])
    }

    function test_escape_makes_no_shot() {
        const panel = make(null)
        field(panel, "newShotButton").clicked()
        const dialog = field(panel, "newShotDialog")
        type(field(panel, "newShortName"), "Auftritt")

        keyClick(Qt.Key_Escape)

        verify(!dialog.opened)
        compare(fake.shotCalls, [])
    }

    function test_nothing_typed_still_makes_the_shot() {
        const panel = make(null)
        field(panel, "newShotButton").clicked()

        field(panel, "newShortName").accepted()

        compare(fake.shotCalls, [["addNamed", "", ""]])
    }

    // A shot that is sure to be refused (cameras locked, no camera) opens no dialog.
    function test_a_refused_new_shot_opens_no_dialog() {
        const panel = make(null)
        fake.allowed = false

        field(panel, "newShotButton").clicked()

        verify(!field(panel, "newShotDialog").opened)
        compare(fake.shotCalls, [])
        fake.allowed = true
    }

    // Refused after OK: the dialog comes back with what was typed.
    function test_a_refusal_after_ok_keeps_the_typed_text() {
        const panel = make(null)
        fake.accept = false
        field(panel, "newShotButton").clicked()
        const dialog = field(panel, "newShotDialog")
        type(field(panel, "newShortName"), "Auftritt")

        field(panel, "newShortName").accepted()

        compare(panel.refused, 1)
        tryVerify(() => dialog.opened)
        compare(field(panel, "newShortName").text, "Auftritt")
    }

    function test_s_opens_the_dialog_too() {
        const panel = make(null)

        keyClick(Qt.Key_S)

        verify(field(panel, "newShotDialog").opened)
    }

    function test_the_short_name_field_sends_its_change() {
        const panel = makeFields(null)

        type(field(panel, "shortNameField"), "Auftritt")
        field(panel, "shortNameField").editingFinished()

        compare(fake.calls, [["s12-3", "short_name", "Auftritt"]])
    }

    // LH-75: the button takes the still of the camera view for the shot.
    function test_the_still_button_takes_the_camera_view() {
        fake.stillCalls = []
        const panel = makeFields(null)

        verify(field(panel, "shotStill").enabled)
        field(panel, "shotStill").clicked()

        compare(fake.stillCalls, ["s12-3"])
    }

    // LH-74: the picture can be taken away; it has a button only with one.
    function test_the_storyboard_picture_is_removed_with_its_button() {
        fake.imageCalls = []
        const panel = makeFields(null)
        verify(!field(panel, "shotImageRemove").enabled)

        panel.shot = Object.assign(row(null), { image: "bilder/a.png", image_url: "file:///x/bilder/a.png" })

        verify(field(panel, "shotImageRemove").enabled)
        field(panel, "shotImageRemove").clicked()
        compare(fake.imageCalls, [["s12-3", ""]])
    }

    // D-05: the fields of the selected shot sit on a card.
    function test_the_fields_sit_on_a_card() {
        const fields = makeFields(null)
        const card = field(fields, "shotDetailsCard")

        verify(card.visible)
        verify(card.width > 0 && card.height > 0)
        compare(card.color, KanteStyle.cardColor)
    }

    // D-49: the fields first, the picture smaller below them.
    function test_the_fields_come_before_the_picture() {
        const panel = makeFields(null)
        const at = name => field(panel, name).mapToItem(panel, 0, 0).y

        verify(at("numberField") < at("cameraBox") + 1)
        verify(at("lensField") < at("cameraView"))
        verify(at("followBox") < at("cameraView"))
        verify(at("cameraView") < at("shotImage"))
    }

    // No scrolling for the first fields in a panel of the height of a 900 px window's shot area.
    function test_the_first_fields_are_in_view() {
        const panel = makeFields(null)
        const number = field(panel, "numberField")
        const bottom = number.mapToItem(panel, 0, number.height).y

        verify(bottom < panel.height, "number field ends at " + bottom + " of " + panel.height)
        // The picture's height is limited, so it does not push the other fields away.
        verify(field(panel, "cameraView").height <= panel.height / 3)
    }

    // A narrow column: no field is wider than the details card (the picture's buttons wrap).
    function test_no_field_sticks_out_of_a_narrow_card() {
        const was = KanteStyle.kind
        KanteStyle.kind = KanteStyle.Kind.Kante
        const panel = createTemporaryObject(fieldsComponent, tc, { width: 360, shot: Object.assign(row(null), { movement_hint: "" }) })
        waitForRendering(panel)
        wait(50)
        const card = field(panel, "shotDetailsCard")
        const right = card.mapToItem(panel, card.width, 0).x
        const sticking = ["numberField", "cameraBox", "lensField", "followBox", "shotImagePick", "shotImageRemove"].filter(name => {
            const item = field(panel, name)
            return item.mapToItem(panel, item.width, 0).x > right + 0.5
        })

        KanteStyle.kind = was
        compare(sticking, [])
    }

    // Types `text` key by key into the item that has the focus.
    function typeKeys(text) {
        for (const c of text) {
            keyClick(c)
        }
    }

    // D-62: the cameras and the figures narrow while typing, and a pick goes to the controller.
    function test_typing_narrows_the_cameras_and_a_pick_is_sent() {
        const box = field(makeFields(null), "cameraBox")

        box.forceActiveFocus()
        verify(box.activeFocus)
        typeKeys("a")
        compare(box.matches, [0])
        keyClick(Qt.Key_Return)

        compare(fake.calls, [["s12-3", "camera", "a"]])
    }

    function test_typing_narrows_the_figures_of_the_follow_and_axis_choosers() {
        const panel = makeFields(null, "burgvogt")
        const follow = field(panel, "followBox")

        follow.forceActiveFocus()
        typeKeys("keine")
        compare(follow.matches, [0])
        keyClick(Qt.Key_Return)
        compare(fake.follows, [["b", ""]])

        const axis = field(panel, "axisBox_b")
        axis.forceActiveFocus()
        typeKeys("eli")
        compare(axis.matches, [0])
        keyClick(Qt.Key_Return)
        compare(fake.axisCalls, [["elisabeth", "elisabeth"]])
    }

    // The list opens on the current entry: Down then Enter picks it again and sends nothing.
    function test_down_and_enter_in_the_follow_chooser_keep_the_figure() {
        const box = field(makeFields(null, "burgvogt"), "followBox")

        box.forceActiveFocus()
        verify(box.activeFocus)
        keyClick(Qt.Key_Down)
        verify(box.popupOpen)
        compare(box.highlighted, 2)
        keyClick(Qt.Key_Return)

        compare(fake.follows.length, 0)
    }
}
