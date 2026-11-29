import QtQuick
import QtTest
import "../../qml"

// ShotVfx (LH-124, D-55): the effect field, the list of the project's points with "needed" and
// "done", and what each sends to the controller.
TestCase {
    id: tc
    name: "ShotVfx"
    width: 480
    height: 600
    visible: true
    when: windowShown

    QtObject {
        id: fake
        property var needs: []
        property var dones: []
        property bool accept: true

        function setVfxNeed(shot, point, on) {
            needs.push([shot, point, on])
            return accept
        }
        function setVfxDone(shot, point, on) {
            dones.push([shot, point, on])
            return accept
        }
    }

    TestTexts { id: de; language: "de" }
    TestTexts { id: en; language: "en" }

    readonly property var points: [
        { id: "clean-plate", name: "Clean Plate" },
        { id: "screen", name: "Green-/Bluescreen" },
        { id: "hdri", name: "HDRI" }
    ]

    Component {
        id: sectionComponent
        ShotVfx {
            width: 480
            texts: de
            controller: fake
            points: tc.points
        }
    }

    function shot(effect, needs, done) {
        return { id: "s12-3", vfx_effect: effect, vfx_needs: needs, vfx_done: done }
    }

    function make(row) {
        fake.needs = []
        fake.dones = []
        fake.accept = true
        const section = createTemporaryObject(sectionComponent, tc, { shot: row })
        verify(section)
        return section
    }

    function point(section, id) {
        return findChild(section, "vfxPoint_" + id)
    }

    function test_a_shot_without_vfx_is_compact() {
        const section = make(shot("", [], []))

        verify(findChild(section, "vfxEffectField"))
        verify(findChild(section, "vfxToggle").visible)
        compare(findChild(section, "vfxToggle").text, "Checkliste zeigen")
        compare(point(section, "screen"), null)
    }

    function test_the_button_opens_and_closes_the_list() {
        const section = make(shot("", [], []))
        const toggle = findChild(section, "vfxToggle")

        toggle.clicked()
        verify(point(section, "clean-plate"))
        compare(toggle.text, "Checkliste ausblenden")

        toggle.clicked()
        compare(point(section, "clean-plate"), null)
    }

    function test_a_shot_with_an_effect_shows_the_list_in_the_project_order() {
        const section = make(shot("Glas ersetzen", [], []))

        verify(!findChild(section, "vfxToggle").visible)
        compare(findChild(section, "vfxEffectField").text, "Glas ersetzen")
        compare(findChild(point(section, "clean-plate"), "vfxNeed").text, "Clean Plate")
        compare(findChild(point(section, "screen"), "vfxNeed").text, "Green-/Bluescreen")
        verify(point(section, "clean-plate").y < point(section, "screen").y)
        verify(point(section, "screen").y < point(section, "hdri").y)
    }

    function test_done_shows_only_for_a_needed_point() {
        const section = make(shot("", ["screen"], ["screen"]))

        verify(findChild(point(section, "screen"), "vfxNeed").checked)
        verify(findChild(point(section, "screen"), "vfxDone").visible)
        verify(findChild(point(section, "screen"), "vfxDone").checked)
        verify(!findChild(point(section, "hdri"), "vfxNeed").checked)
        verify(!findChild(point(section, "hdri"), "vfxDone").visible)
    }

    function test_a_needed_point_not_ticked_is_open() {
        const section = make(shot("", ["hdri"], []))

        verify(findChild(point(section, "hdri"), "vfxDone").visible)
        verify(!findChild(point(section, "hdri"), "vfxDone").checked)
    }

    function test_switching_a_point_on_and_off_is_sent() {
        const section = make(shot("Glas", [], []))
        const need = findChild(point(section, "hdri"), "vfxNeed")

        need.toggle()
        need.toggled()
        compare(fake.needs, [["s12-3", "hdri", true]])

        // The controller made it a need: the shot now says so.
        section.shot = shot("Glas", ["hdri"], [])
        verify(need.checked)

        need.toggle()
        need.toggled()
        compare(fake.needs[1], ["s12-3", "hdri", false])
    }

    function test_ticking_done_is_sent() {
        const section = make(shot("", ["screen"], []))
        const box = findChild(point(section, "screen"), "vfxDone")

        box.toggle()
        box.toggled()

        compare(fake.dones, [["s12-3", "screen", true]])
    }

    function test_a_refusal_is_told_and_the_switch_follows_the_shot() {
        const section = make(shot("Glas", [], []))
        const need = findChild(point(section, "hdri"), "vfxNeed")
        const turned = []
        section.turnedDown.connect(() => turned.push(true))
        fake.accept = false

        need.toggle()
        need.toggled()

        compare(turned.length, 1)
        verify(!need.checked)
    }

    function test_the_shot_changing_shows_the_new_needs() {
        const section = make(shot("Glas", ["hdri"], []))

        section.shot = shot("Glas", ["hdri", "screen"], [])

        verify(findChild(point(section, "screen"), "vfxNeed").checked)
    }

    function test_a_changed_effect_is_sent_and_an_unchanged_one_is_not() {
        const section = make(shot("Glas", [], []))
        const field = findChild(section, "vfxEffectField")
        const sent = []
        section.effectEdited.connect(text => sent.push(text))

        field.editingFinished()
        compare(sent.length, 0)

        field.remove(0, field.length)
        field.insert(0, "Himmel")
        field.editingFinished()
        compare(sent, ["Himmel"])
    }

    // A click on a switch right after the effect field lost the keyboard: the refresh that the
    // effect (or a new project list) brings must not rebuild the rows, or the click is lost.
    function test_a_refresh_keeps_the_rows() {
        const section = make(shot("", [], []))
        findChild(section, "vfxToggle").clicked()
        const before = point(section, "hdri")

        section.shot = shot("Glas", [], [])
        verify(point(section, "hdri") === before, "the effect rebuilt the rows")

        section.points = tc.points.map(p => ({ id: p.id, name: p.name + "!" }))
        verify(point(section, "hdri") === before, "a new list rebuilt the rows")
        compare(findChild(before, "vfxNeed").text, "HDRI!")

        section.shot = shot("Glas", ["hdri"], [])
        verify(point(section, "hdri") === before, "a need rebuilt the rows")
    }

    // The rows of an item whose objectName starts with `prefix`, in their order on screen.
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
        const section = make(shot("", ["hdri"], []))

        section.points = tc.points.slice().reverse()
        // The layout places moved rows on its next polish.
        const order = () => rowsOf(section, "vfxPoint_").map(r => r.objectName).join(",")
        const wanted = tc.points.slice().reverse().map(p => "vfxPoint_" + p.id).join(",")
        tryCompare({ get value() { return order() } }, "value", wanted)
    }

    function test_another_shot_starts_compact_again() {
        const section = make(shot("", [], []))
        findChild(section, "vfxToggle").clicked()
        verify(point(section, "hdri"))

        // The same shot refreshed keeps the list open.
        section.shot = shot("", [], [])
        verify(point(section, "hdri"))

        section.shot = { id: "s12-4", vfx_effect: "", vfx_needs: [], vfx_done: [] }
        compare(point(section, "hdri"), null)
    }

    function test_the_texts_exist_in_both_languages() {
        for (const key of ["field.vfx", "vfx.show", "vfx.hide", "vfx.done", "field.effect"]) {
            verify(de.t(key) !== key, "de " + key)
            verify(en.t(key) !== key, "en " + key)
        }
    }
}
