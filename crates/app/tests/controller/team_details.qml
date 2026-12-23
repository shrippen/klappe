import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// N-52, N-53, N-54 through the real controller: the details and the agency of a person go in with
// one Apply, a distribution list gives its addresses, the marks of a role are stored, and each
// change is one undo step.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    TeamView {
        id: team
        width: 1000
        height: 600
        texts: texts
        controller: ctl
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function project() {
        return JSON.parse(ctl.projectJson)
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

    // The first thing wrong; "" when all is as it should be.
    function run() {
        const jo = ctl.addPerson("Jo Berg", "cast")
        const persons = child(team, "teamPersons")
        persons.pick(jo)
        const form = child(team, "personForm")
        child(form, "heightField").text = "182 cm"
        child(form, "allergiesField").text = "Nuss"
        child(form, "mailField").text = "jo@example.org"
        child(form, "agencyBox").newEntered("Nordlicht")
        form.apply()
        let row = project().persons.find(p => p.id === jo)
        if (row.height !== "182 cm" || row.allergies !== "Nuss" || row.agency !== "Nordlicht") {
            return "person: " + JSON.stringify(row)
        }
        ctl.undo()
        row = project().persons.find(p => p.id === jo)
        if (row.height !== undefined && row.height !== "" || project().agencies.length !== 0) {
            return "one undo must take back the form: " + JSON.stringify(row)
        }
        ctl.redo()
        return runList(jo) || runFlags()
    }

    function runList(jo) {
        const agency = project().agencies[0].id
        if (!ctl.editAgency(agency, "Nordlicht", "Kim", "030", "kim@example.org")) {
            return "agency: " + ctl.status
        }
        const list = ctl.addList("Cast")
        if (list === "" || !ctl.setListMembers(list, JSON.stringify([jo]), JSON.stringify([agency]))) {
            return "list: " + ctl.status
        }
        if (project().lists[0].addresses !== "jo@example.org, kim@example.org") {
            return "addresses: " + project().lists[0].addresses
        }
        if (ctl.addList("cast") !== "" || ctl.status === "") {
            return "a second list of the name must be refused"
        }
        if (!ctl.renameList(list, "Alle") || !ctl.removeList(list) || !ctl.removeAgency(agency)) {
            return "removing: " + ctl.status
        }

        return ""
    }

    function runFlags() {
        const anna = project().characters[0].id
        if (!ctl.setRoleFlags(anna, true, true)) {
            return "flags: " + ctl.status
        }
        const profile = () => project().characters.find(c => c.id === anna).profile
        if (!profile().off_only || !profile().minor) {
            return "profile: " + JSON.stringify(profile())
        }
        ctl.undo()
        if (profile().off_only) {
            return "undo of the marks: " + JSON.stringify(profile())
        }
        return ""
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            const wrong = root.run()
            if (wrong !== "") {
                return root.fail(wrong + " (" + ctl.status + ")")
            }
            Qt.exit(0)
        }
    }
}
