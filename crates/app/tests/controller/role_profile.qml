import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The profile of a role (K-60) through the real controller: one undo step per change, refused
// ages, a rename keeps the profile, and the form shows what the controller holds.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    CastingView {
        id: casting
        width: 1000
        height: 600
        texts: texts
        controller: ctl
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function role(id) {
        return JSON.parse(ctl.projectJson).characters.find(c => c.id === id)
    }

    // The child of `item` called `name`, at any depth.
    function child(item, name) {
        for (const c of item.children) {
            const found = c.objectName === name ? c : child(c, name)
            if (found) {
                return found
            }
        }
        return null
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            const anna = JSON.parse(ctl.projectJson).characters[0]
            const id = anna.id

            if (!ctl.setRoleProfile(id, "lead", "female", " Ein Satz. ", "Zeile 1\\nZeile 2")
                    || !ctl.setRoleAges(id, "30", "40")) {
                return root.fail("profile was refused: " + ctl.status)
            }
            const set = role(id).profile
            if (set.role_size !== "lead" || set.gender !== "female" || set.summary !== "Ein Satz."
                    || set.description !== "Zeile 1\\nZeile 2" || set.age_from !== 30 || set.age_to !== 40) {
                return root.fail("profile: " + JSON.stringify(set))
            }
            for (const [from, to] of [["41", "40"], ["x", ""], ["", "121"]]) {
                if (ctl.setRoleAges(id, from, to) || ctl.status === "" || role(id).profile.age_from !== 30) {
                    return root.fail("ages must be refused: " + from + "-" + to)
                }
            }
            if (ctl.setRoleProfile(id, "huge", "", "", "") || ctl.setRoleProfile("nobody", "", "", "", "")) {
                return root.fail("an unknown size and character must be refused")
            }

            // One change, one step.
            ctl.undo()
            if (role(id).profile.age_from !== undefined || role(id).profile.role_size !== "lead") {
                return root.fail("undo of the ages: " + JSON.stringify(role(id).profile))
            }
            ctl.redo()

            if (!ctl.editCharacter(id, anna.name + " Neu", anna.short, anna.color, anna.group, "", "[]")
                    || role(id).profile.summary !== "Ein Satz.") {
                return root.fail("a rename must keep the profile: " + ctl.status)
            }

            child(child(casting, "roleList"), "role." + id).clicked()
            const form = child(casting, "profileForm")
            if (child(form, "ageFromField").text !== "30" || child(form, "summaryField").text !== "Ein Satz.") {
                return root.fail("the form does not show the profile")
            }
            child(form, "summaryField").text = "Anders."
            child(child(casting, "roleList"), "role." + JSON.parse(ctl.projectJson).characters[1].id).clicked()
            if (role(id).profile.summary !== "Anders.") {
                return root.fail("typed input was lost when the role changed: " + ctl.status)
            }

            Qt.exit(0)
        }
    }
}
