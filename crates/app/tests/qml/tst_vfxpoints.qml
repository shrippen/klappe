import QtQuick
import QtTest
import "../../qml"

// VfxPoints (LH-125, D-55): the project's checklist as names that rename, crosses that remove
// and a field that adds; a refusal shows its reason beside the list.
TestCase {
    id: tc
    name: "VfxPoints"
    width: 480
    height: 800
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property string status: ""
        property var calls: []
        property bool accept: true

        function answer(name, args, ok) {
            calls.push([name].concat(args))
            if (!accept) {
                status = "In use"
            }
            return accept && ok
        }
        function clearStatus() { status = "" }
        function addVfxPoint(name) { return answer("add", [name], true) ? "neu" : "" }
        // The section under test; a rename or a removal hands it a new list, as the controller
        // does with every new projectJson.
        property var section: null
        function renameVfxPoint(id, name) {
            const ok = answer("rename", [id, name], true)
            if (ok && section) {
                section.points = section.points.map(p => p.id === id ? { id: p.id, name: name } : { id: p.id, name: p.name })
            }
            return ok
        }
        function removeVfxPoint(id) {
            const ok = answer("remove", [id], true)
            if (ok && section) {
                section.points = section.points.filter(p => p.id !== id).map(p => ({ id: p.id, name: p.name }))
            }
            return ok
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    Component {
        id: component
        VfxPoints {
            width: 480
            texts: de
            controller: fake
            points: [{ id: "clean-plate", name: "Clean Plate" }, { id: "hdri", name: "HDRI" }]
        }
    }

    function make() {
        fake.calls = []
        fake.status = ""
        fake.accept = true
        const section = createTemporaryObject(component, tc)
        verify(section)
        fake.section = section
        return section
    }

    function name(section, id) {
        return findChild(findChild(section, "vfxRow_" + id), "vfxName")
    }

    function type(field, text) {
        field.remove(0, field.length)
        field.insert(0, text)
    }

    function test_the_points_show_in_the_projects_order() {
        const section = make()

        compare(name(section, "clean-plate").text, "Clean Plate")
        compare(name(section, "hdri").text, "HDRI")
        verify(findChild(section, "vfxRow_clean-plate").y < findChild(section, "vfxRow_hdri").y)
        verify(!findChild(section, "vfxNone").visible)
    }

    function rowsOf(item, prefix) {
        let found = []
        for (const child of item.children) {
            if (child.objectName.startsWith(prefix) && child.visible) {
                found.push(child)
            }
            found = found.concat(rowsOf(child, prefix))
        }
        return found.sort((a, b) => a.mapToItem(null, 0, 0).y - b.mapToItem(null, 0, 0).y)
    }

    // Another project (or a merged list) holds the same points in another order.
    function test_the_rows_follow_a_new_order() {
        const section = make()

        section.points = [{ id: "hdri", name: "HDRI" }, { id: "clean-plate", name: "Clean Plate" }]
        // The layout places moved rows on its next polish.
        const order = () => rowsOf(section, "vfxRow_").map(r => r.objectName).join(",")
        tryCompare({ get value() { return order() } }, "value", "vfxRow_hdri,vfxRow_clean-plate")
    }

    function test_an_empty_list_says_so() {
        const section = make()

        section.points = []

        verify(findChild(section, "vfxNone").visible)
    }

    function test_a_renamed_point_is_sent_and_an_unchanged_one_is_not() {
        const section = make()
        const field = name(section, "hdri")

        field.editingFinished()
        compare(fake.calls.length, 0)

        type(field, "HDR-Bild")
        field.editingFinished()
        compare(fake.calls, [["rename", "hdri", "HDR-Bild"]])
    }

    function test_a_refused_rename_shows_the_reason_and_the_old_name() {
        const section = make()
        const field = name(section, "hdri")
        fake.accept = false

        type(field, "")
        field.editingFinished()

        compare(findChild(section, "vfxError").text, "In use")
        verify(findChild(section, "vfxError").visible)
        compare(field.text, "HDRI")
        compare(fake.status, "")
    }

    function test_the_cross_removes_the_point() {
        const section = make()

        findChild(findChild(section, "vfxRow_hdri"), "vfxRemove").clicked()

        compare(fake.calls, [["remove", "hdri"]])
        verify(!findChild(section, "vfxError").visible)
    }

    // A click on a cross while another name is typed: the focus loss renames, the new list must
    // not rebuild the cross that is being pressed.
    function test_a_cross_clicked_while_another_name_is_typed_still_removes() {
        const section = make()
        const field = name(section, "clean-plate")
        field.forceActiveFocus()
        type(field, "Clean Plate 2")
        const cross = findChild(findChild(section, "vfxRow_hdri"), "vfxRemove")

        mouseClick(cross)

        compare(fake.calls, [["rename", "clean-plate", "Clean Plate 2"], ["remove", "hdri"]])
        compare(section.points.length, 1)
    }

    function test_a_point_in_use_is_refused_with_the_service_text() {
        const section = make()
        fake.accept = false

        findChild(findChild(section, "vfxRow_hdri"), "vfxRemove").clicked()

        verify(findChild(section, "vfxError").visible)
        compare(findChild(section, "vfxError").text, "In use")
    }

    function test_a_new_point_is_added_and_the_field_cleared() {
        const section = make()
        const field = findChild(section, "vfxAddField")

        type(field, "Stunt-Doppel")
        field.accepted()

        compare(fake.calls, [["add", "Stunt-Doppel"]])
        compare(field.text, "")
    }

    function test_an_empty_name_adds_nothing() {
        const section = make()
        const field = findChild(section, "vfxAddField")

        type(field, "   ")
        field.accepted()

        compare(fake.calls.length, 0)
    }

    function test_a_refused_new_point_keeps_the_text_and_says_why() {
        const section = make()
        const field = findChild(section, "vfxAddField")
        fake.accept = false

        type(field, "HDRI")
        field.accepted()

        compare(field.text, "HDRI")
        verify(findChild(section, "vfxError").visible)
    }

    function test_typing_clears_the_reason() {
        const section = make()
        const field = findChild(section, "vfxAddField")
        fake.accept = false
        type(field, "x")
        field.accepted()
        verify(findChild(section, "vfxError").visible)

        field.textEdited()

        verify(!findChild(section, "vfxError").visible)
    }

    function test_the_texts_exist_in_both_languages() {
        for (const key of ["vfx.title", "vfx.hint", "vfx.add", "vfx.remove", "vfx.none"]) {
            verify(de.t(key) !== key, "de " + key)
            verify(en.t(key) !== key, "en " + key)
        }
    }
}
