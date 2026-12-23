import QtQuick
import QtCore
import QtQuick.Window
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// Blocked times (N-51) from the input to the red strip: entered in the dialog of a location and
// of a person, shown on the shooting schedule once the day has that date, without the person's
// title, and taken back by undo.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    property string location: ""
    property string person: ""
    property string scene: ""

    Window {
        transientParent: null
        visible: true
        width: 1500
        height: 900

        BlockedPane {
            id: place
            width: 600
            texts: texts
            controller: ctl
            kind: "Location"
            ownerId: root.location
            times: root.location === "" ? [] : root.project().locations.find(l => l.id === root.location).blocked
        }
        BlockedPane {
            id: cast
            x: 700
            width: 600
            texts: texts
            controller: ctl
            kind: "Person"
            ownerId: root.person
            times: root.person === "" ? [] : root.project().persons.find(p => p.id === root.person).blocked
        }
        DrehplanView {
            id: view
            y: 500
            width: 1500
            height: 400
            tierWidth: 1500
            texts: texts
            controller: ctl
        }
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // Parsed again after each change.
    function project() {
        const revision = ctl.projectJson
        return JSON.parse(revision)
    }

    // The child of `item` called `name`, at any depth, popups included.
    function child(item, name) {
        const inside = item.contentItem !== undefined ? [item.contentItem] : []
        for (const c of Array.from(item.data || []).concat(inside)) {
            if (!c) {
                continue
            }
            const found = c.objectName === name ? c : child(c, name)
            if (found) {
                return found
            }
        }
        return null
    }

    // Enters one day of March 2027 through the pane's dialog.
    function enter(pane, day, title) {
        pane.begin("2027-03-" + day, "2027-03-" + day)
        const dialog = child(pane, "blockedDialog")
        child(dialog, "titleField").text = title
        dialog.accept()
        return ctl.status === ""
    }

    // A version and a day with the scene, then the blocked times.
    function prepare() {
        // The example names no cast: a person for the first character of the first scene shot.
        const shot = project().scenes.find(s => s.location !== "")
        if (!shot) {
            return "no scene with a location: " + JSON.stringify(project().scenes)
        }
        scene = shot.id
        const figure = project().characters[0].id
        const jo = ctl.addPerson("Jo Berg", "cast")
        if (jo === "" || !ctl.fixCast(figure, jo)) {
            return "no cast: " + ctl.status
        }
        view.addVersion("A", "")
        view.addDay()
        view.change("PlaceStrip", { day: view.days[0].id, at: 0, strip: { kind: "scene", scene: scene } })
        view.change("EditDay", { day: view.days[0].id, date: "2027-03-15", unit: 1 })
        if (view.days[0].strips.length !== 1 || view.days[0].blocked.length !== 0) {
            return "no plan: " + JSON.stringify(view.days)
        }
        // The scene needs Jo only if the figure is in it.
        ctl.addSceneCharacter(scene, figure)
        location = shot.location
        person = jo
        return ""
    }

    function run() {
        if (!enter(place, "15", "Führung") || !enter(cast, "15", "Theater Hamburg")) {
            return "not entered: " + ctl.status
        }
        view.reload()
        const said = view.days[0].blocked.map(b => b.kind + ":" + b.title).join()
        if (said !== "location:Führung,person:") {
            return "day: " + said
        }
        if (view.days[0].strips[0].blocked.length !== 2) {
            return "strip: " + JSON.stringify(view.days[0].strips[0])
        }
        if (ctl.scheduleJson("", "[]").includes("Theater Hamburg")) {
            return "the schedule holds the person's title"
        }
        const list = child(view, "dayRows")
        list.forceLayout()
        const strip = child(list, "strip." + scene)
        const mark = strip ? child(strip, "blocked") : null
        if (!mark || !mark.visible) {
            return "no red strip"
        }

        // Each entry is one undo step.
        ctl.undo()
        view.reload()
        if (view.days[0].blocked.length !== 1) {
            return "undo: " + JSON.stringify(view.days[0].blocked)
        }
        return ""
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/sperr-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            const wrong = root.prepare()
            if (wrong !== "") {
                return root.fail(wrong + " (" + ctl.status + ")")
            }
            steps.start()
        }
    }

    Timer {
        id: steps
        interval: 400
        onTriggered: {
            const wrong = root.run()
            if (wrong !== "") {
                return root.fail(wrong + " (" + ctl.status + ")")
            }
            Qt.exit(0)
        }
    }
}
