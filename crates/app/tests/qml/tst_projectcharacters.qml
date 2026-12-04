import QtQuick
import QtTest
import "../../qml"

// ProjectDialog (LH-01, D-08): what the forms of characters, groups and figures send.
ProjectDialogCase {
    id: tc
    name: "ProjectCharacters"

    function test_a_new_character_gets_a_free_colour_and_a_label() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "characterForm")
        showTab(pd, 3)

        press(listOf(pd, "characterList"), "add")
        verify(form.visible)
        // Purple, blue and green are taken; red is the first label colour left.
        compare(findChild(form, "colorPicker").currentIndex, 0)

        findChild(form, "nameField").text = "graf"
        findChild(form, "nameField").textEdited()
        compare(findChild(form, "shortField").text, "G")
        press(form, "apply")

        compare(fake.calls, [["addCharacter", "graf", "G", "red", 0, ""]])
    }

    function test_a_character_edit_keeps_its_colour_and_picks_another() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)

        const form = select(pd, "characterList", "characterForm", "elisabeth")
        compare(findChild(form, "colorPicker").currentIndex, 6)

        findChild(form, "colorPicker").picked(3)
        press(form, "apply")

        compare(fake.calls, [["editCharacter", "elisabeth", "Elisabeth", "E", "green", 0, "", "[]"]])
    }

    function test_a_new_group_sends_its_head_count() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "characterForm")
        showTab(pd, 3)

        press(listOf(pd, "characterList"), "add")
        compare(findChild(form, "groupSwitch").checked, false)
        compare(findChild(form, "groupSize").visible, false)

        findChild(form, "nameField").text = "Wachen"
        findChild(form, "groupSwitch").checked = true
        compare(findChild(form, "groupSize").visible, true)
        findChild(form, "groupSize").value = 6
        press(form, "apply")

        compare(fake.calls[0][4], 6)
    }

    function test_a_group_edit_starts_from_its_count_and_can_become_single() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)

        const form = select(pd, "characterList", "characterForm", "gaeste")
        compare(findChild(form, "groupSwitch").checked, true)
        compare(findChild(form, "groupSize").value, 12)

        findChild(form, "groupSwitch").checked = false
        press(form, "apply")

        compare(fake.calls, [["editCharacter", "gaeste", "Gäste", "G", "green", 0, "", "[]"]])
    }

    // LH-25: the size is typed in metres; empty is the standard.
    function test_a_new_figure_sends_the_typed_size() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "characterForm")
        showTab(pd, 3)

        press(listOf(pd, "characterList"), "add")
        compare(findChild(form, "sizeField").text, "")

        findChild(form, "nameField").text = "Kutsche"
        findChild(form, "sizeField").text = "4,5"
        press(form, "apply")

        compare(fake.calls[0][5], "4,5")
    }

    function test_a_figure_edit_starts_from_its_size_and_can_return_to_standard() {
        const pd = make()
        opened(pd)
        showTab(pd, 3)

        const form = select(pd, "characterList", "characterForm", "burgvogt")
        compare(findChild(form, "sizeField").text, de.num(2.4, 2))

        findChild(form, "sizeField").text = ""
        press(form, "apply")

        compare(fake.calls[0].slice(0, 2), ["editCharacter", "burgvogt"])
        compare(fake.calls[0][6], "")
    }

    function test_the_group_size_is_limited_to_two_to_999() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "characterForm")
        showTab(pd, 3)

        press(listOf(pd, "characterList"), "add")

        compare(findChild(form, "groupSize").from, 2)
        compare(findChild(form, "groupSize").to, 999)
    }

    function test_the_short_label_has_room_for_three_letters() {
        const pd = make()
        opened(pd)
        const form = findChild(pd, "characterForm")
        showTab(pd, 3)

        press(listOf(pd, "characterList"), "add")

        compare(findChild(form, "shortField").maximumLength, 3)
    }
}
