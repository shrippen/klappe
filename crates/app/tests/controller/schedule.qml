import QtQuick
import QtCore
import QtQuick.Window
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The shooting schedule (D-79) through the real controller and its view: the empty state, a
// version and days made, a strip dragged onto a day, to another day and back off it, the same by
// key, a note, each as one undo step, and the versions.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    // The drags need the view laid out, so it stands in a window.
    Window {
        // Without this the window waits for one around `root`, which has none: never shown, so
        // nothing in it gets a size.
        transientParent: null
        visible: true
        width: 1500
        height: 800

        DrehplanView {
            id: view
            anchors.fill: parent
            tierWidth: 1500
            texts: texts
            controller: ctl
        }
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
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

    // The scene numbers of day `n`, moves and breaks by their kind.
    function on(n) {
        return view.days[n].strips.map(s => s.kind === "scene" ? s.number : s.kind).join()
    }

    function open() {
        return view.open.map(s => s.number).join()
    }

    // Drags the strip `source` by mouse positions to the middle of `target` (below it: `dy`).
    function drag(source, target, dy) {
        view.press()
        view.dragTo(source, target.mapToItem(view, target.width / 2, target.height / 2 + dy))
        view.drop()
    }

    function source(name) {
        const list = child(view, "dayRows")
        const row = child(list, name) || child(child(view, "openRows"), name)
        list.forceLayout()
        return row
    }

    // A version and two days; the lists are laid out before the drags begin (`run`).
    function plan() {
        const state = child(view, "noSchedule")
        if (!state.visible || view.shown !== null) {
            return "no empty state"
        }
        view.addVersion("Fassung A", "")
        if (state.visible || view.versions.length !== 1 || !view.versions[0].active || open() !== "1,2,3,4") {
            return "version not made: " + JSON.stringify(view.versions) + " " + open()
        }
        view.addDay()
        view.addDay()
        if (view.days.length !== 2 || !child(view, "noDays") || child(view, "noDays").visible) {
            return "days not made: " + view.days.length
        }
        return ""
    }

    // The steps, one after the other; the first that fails says why.
    function run() {
        for (const step of [ontoDays, betweenDays, byKey, notesAndDays, freeLines, versions, byRules, reports]) {
            const wrong = step()
            if (wrong !== "") {
                return wrong
            }
        }
        return ""
    }

    // The strip of the first scene on day `n` at `at`, as a key names it.
    function keyed(n, at) {
        const day = view.days[n]
        return { kind: "scene", day: day.id, at: at, scene: day.strips[at].scene }
    }

    function ontoDays() {
        // Onto a day: from the scenes on no day onto the empty day's line.
        const [d1, d2] = view.days.map(d => d.id)
        const list = child(view, "dayRows")
        const column = child(view, "openRows")
        list.forceLayout()
        column.forceLayout()
        let strip = source("strip." + view.open[0].scene)
        if (!strip) {
            return "no strip for scene 1"
        }
        drag(strip.source, source("empty." + d1), 0)
        if (on(0) !== "1" || open() !== "2,3,4") {
            return "drag onto a day: " + on(0) + " / " + open()
        }
        list.forceLayout()
        column.forceLayout()
        drag(source("strip." + view.open[0].scene).source, source("strip." + view.days[0].strips[0].scene), 4)
        if (on(0) !== "1,2") {
            return "drag behind a strip: " + on(0)
        }

        return ""
    }

    function betweenDays() {
        const d2 = view.days[1].id
        const list = child(view, "dayRows")
        // Within the day, then to the other day.
        list.forceLayout()
        drag(source("strip." + view.days[0].strips[1].scene).source,
             source("strip." + view.days[0].strips[0].scene), -4)
        if (on(0) !== "2,1") {
            return "drag within a day: " + on(0)
        }
        list.forceLayout()
        drag(source("strip." + view.days[0].strips[0].scene).source, source("empty." + d2), 0)
        if (on(0) !== "1" || on(1) !== "2") {
            return "drag between days: " + on(0) + " / " + on(1)
        }

        // Off the day; one undo step brings it back.
        list.forceLayout()
        drag(source("strip." + view.days[1].strips[0].scene).source, child(view, "openColumn"), 0)
        if (on(1) !== "" || open() !== "2,3,4") {
            return "drag off a day: " + on(1) + " / " + open()
        }
        ctl.undo()
        if (on(1) !== "2" || open() !== "3,4") {
            return "undo: " + on(1) + " / " + open()
        }
        ctl.undo()
        if (on(0) !== "2,1" || on(1) !== "") {
            return "one step for a move between days: " + on(0) + " / " + on(1)
        }

        // Where it stands already is no step.
        list.forceLayout()
        const step = ctl.editRevision
        drag(source("strip." + view.days[0].strips[0].scene).source,
             source("strip." + view.days[0].strips[0].scene), 4)
        if (ctl.editRevision !== step) {
            return "a drop in place made a step"
        }

        return ""
    }

    // Down within the day, on into the next, onto the scenes on no day and back.
    function byKey() {
        const d2 = view.days[1].id
        const second = keyed(0, 0)
        view.nudge(second, 1)
        if (on(0) !== "1,2") {
            return "key down: " + on(0)
        }
        view.nudge(Object.assign({}, second, { at: 1 }), 1)
        if (on(0) !== "1" || on(1) !== "2") {
            return "key into the next day: " + on(0) + " / " + on(1)
        }
        view.keyed(Object.assign({}, second, { day: d2 }), { key: Qt.Key_Delete, modifiers: 0 }, view)
        if (on(1) !== "" || open() !== "2,3,4") {
            return "key delete: " + on(1) + " / " + open()
        }
        view.currentDay = d2
        view.keyed({ kind: "scene", day: "", at: 0, scene: second.scene },
                   { key: Qt.Key_Left, modifiers: Qt.AltModifier }, view)
        if (on(1) !== "2") {
            return "key onto a day: " + on(1)
        }
        return ""
    }

    // A break, its note, and the strip moved as one step; then the day itself.
    function notesAndDays() {
        const d1 = view.days[0].id
        view.change("PlaceStrip", { day: d1, at: 0, strip: { kind: "break", note: "" } })
        view.change("EditLine", { day: d1, at: 0, note: "Mittag", duration: "", no_print: false })
        if (on(0) !== "break,1" || view.days[0].strips[0].note !== "Mittag") {
            return "break: " + on(0)
        }
        view.nudge({ kind: "break", day: d1, at: 0, scene: "" }, 1)
        if (on(0) !== "1,break") {
            return "break moved: " + on(0)
        }
        view.moveDay(d1, 1)
        if (view.days[1].id !== d1) {
            return "day not moved"
        }
        view.change("EditDay", { day: d1, date: "2027-03-15", unit: 2, kind: "shoot" })
        if (view.days[1].date !== "2027-03-15" || view.days[1].unit !== 2) {
            return "day not edited: " + JSON.stringify(view.days[1])
        }
        view.removeDay(d1)
        if (view.days.length !== 1 || open() !== "1,3,4") {
            return "day not removed: " + open()
        }

        return ""
    }

    // N-02: a timed line in the day's time, kept and inserted again, a day off without a number;
    // a time that cannot be read is refused. It ends as it began.
    function freeLines() {
        const day = view.days[0].id
        const before = ctl.editRevision
        const count = view.days[0].strips.length
        const line = { day: day, at: count, kind: "rebuild", note: "Licht", duration: "bald", no_print: false }
        if (view.change("AddLine", line) || ctl.editRevision !== before) {
            return "a bad duration was taken"
        }
        view.change("AddLine", Object.assign(line, { duration: "1:30" }))
        if (view.days[0].free !== "1:30" || view.days[0].strips[count].duration !== "1:30") {
            return "timed line: " + JSON.stringify(view.days[0])
        }
        view.remember({ day: day, at: count })
        view.insertTemplate(0, day, 0)
        if (view.shown.templates.length !== 1 || view.days[0].free !== "3:00") {
            return "kept line: " + JSON.stringify(view.shown.templates) + view.days[0].free
        }
        view.change("EditDay", { day: day, date: null, unit: 1, kind: "off" })
        if (view.days[0].kind !== "off" || view.days[0].number !== null) {
            return "day off: " + JSON.stringify(view.days[0])
        }
        view.forgetTemplate(0)
        if (view.shown.templates.length !== 0) {
            return "template not forgotten"
        }
        // Five steps: the line, the keeping, the insert, the day off, the forgetting.
        for (let i = 0; i < 5; i++) {
            ctl.undo()
        }
        const after = view.days[0]
        if (after.strips.length !== count || after.kind !== "shoot" || view.shown.templates.length !== 0) {
            return "undo of the free lines: " + JSON.stringify(after)
        }
        return ""
    }

    // A copy is shown, not active; made active it has the star; deleted, the active one shows.
    function versions() {
        const first = view.versionId
        view.addVersion("B", first)
        if (view.versions.length !== 2 || view.versionId === first || view.shown.active
                || view.days.length !== 1) {
            return "copy: " + JSON.stringify(view.versions)
        }
        view.askVersion("activate")
        if (!view.shown.active || view.versions.filter(v => v.active).length !== 1) {
            return "activate: " + JSON.stringify(view.versions)
        }
        view.change("RenameSchedule", { name: "Sommer" })
        if (view.shown.name !== "Sommer") {
            return "rename: " + view.shown.name
        }
        view.askVersion("remove")
        if (view.versions.length !== 1 || view.versionId !== first) {
            return "remove: " + JSON.stringify(view.versions)
        }
        return ""
    }

    // N-03, N-05: a rough plan as a new version and its days split anew, each one undo step.
    function byRules() {
        const count = view.versions.length
        const scenes = view.shown.book.length
        const rough = { RoughPlan: { name: "Rohplan", sort: ["setting", "book"], by: "scenes", limit: "3" } }
        const preview = JSON.parse(ctl.previewSchedule(JSON.stringify(rough)))
        if (preview.days !== Math.ceil(scenes / 3)) {
            return "preview: " + JSON.stringify(preview)
        }
        if (!view.makeVersion(rough) || view.versions.length !== count + 1 || view.shown.name !== "Rohplan"
                || view.days.length !== preview.days || view.open.length !== 0) {
            return "rough plan: " + JSON.stringify(view.shown)
        }
        const split = { SplitDays: { schedule: view.versionId, by: "scenes", limit: "1" } }
        const before = ctl.editRevision
        if (ctl.editSchedule(JSON.stringify({ SplitDays: { schedule: view.versionId, by: "scenes", limit: "x" } }))
                || ctl.editRevision !== before) {
            return "a bad limit was taken"
        }
        if (!ctl.editSchedule(JSON.stringify(split))) {
            return "split refused"
        }
        view.reload()
        if (view.days.length !== scenes) {
            return "split: " + view.days.length
        }
        ctl.undo()
        if (view.days.length !== preview.days) {
            return "undo of the split: " + view.days.length
        }
        ctl.undo()
        if (view.versions.length !== count) {
            return "undo of the rough plan: " + view.versions.length
        }
        return ""
    }

    // The reports by shooting day are of the version on view, not of the active one (N-24).
    function reports() {
        const days = () => JSON.parse(ctl.reportTables("komparsen", "")).tables[0].head.length - 2
        const active = view.versionId
        if (!JSON.parse(ctl.projectJson).reports_ready.includes("dood") || days() !== 1) {
            return "reports of the plan: " + ctl.reportTables("komparsen", "")
        }
        view.addVersion("C", active)
        view.addDay()
        if (view.shown.active || days() !== 2) {
            return "report of the version on view: " + days()
        }
        view.askVersion("remove")
        if (days() !== 1) {
            return "report after the version is gone: " + days()
        }
        // What can be reported follows the version on view, also without an edit.
        const ready = () => JSON.parse(ctl.projectJson).reports_ready.includes("dood")
        view.addVersion("Leer", "")
        const empty = view.versionId
        view.versionId = active
        if (!ready()) {
            return "no report of the plan with days"
        }
        view.versionId = empty
        if (ready()) {
            return "report of the version without days"
        }
        view.askVersion("remove")

        return ""
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/drehplan-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }
            const wrong = root.plan()
            if (wrong !== "") {
                return root.fail(wrong + " (" + ctl.status + ")")
            }
            drags.start()
        }
    }

    Timer {
        id: drags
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
