import QtQuick

// A controller for the schedule module: `board` is what `scheduleJson` answers, `edits` what
// was sent. `apply(edit)`, if set, changes the board as the edit would.
QtObject {
    id: fake

    property bool loaded: true
    property string status: ""
    property string sceneId: ""
    property int sessionRevision: 0
    property var edits: []
    property var picked: []
    property var board: fake.example()
    property var apply: null

    function scene(id, number, synopsis, tone) {
        return { kind: "scene", scene: id, number: number, heading: "INT. SAAL " + number, place: "SAAL " + number,
                 setting: "INT", time: "TAG", tone: tone === undefined ? "int-day" : tone, synopsis: synopsis,
                 length: "1 3/8", not_in_book: false, eighths: 11, cast: [1, 2], note: "", duration: "", no_print: false }
    }

    function day(id, strips) {
        const n = Number(id.slice(1))
        return { id: id, date: "2027-03-15", kind: "shoot", number: n, unit: 1, strips: strips, scenes: strips.length, eighths: 11,
                 prestop_s: 250, planned_min: 540, pages: "1 3/8", prestop: "4:10", planned: "9:00", free: "" }
    }

    function example() {
        return {
            versions: [{ id: "a", name: "A", active: true }],
            shown: { id: "a", name: "A", active: true,
                     days: [day("d1", [scene("s1", "1", "Die Wache schläft."), scene("s2", "2", "")]),
                            day("d2", [scene("s3", "3", "", "")])],
                     unscheduled: [scene("s4", "4", "")], templates: [] }
        }
    }

    // `count` days of eight scenes each, `l<day>-<at>`: far more than a view shows.
    function longPlan(count) {
        const board = example()
        board.shown.days = []
        for (let n = 1; n <= count; n++) {
            const strips = []
            for (let at = 0; at < 8; at++) {
                strips.push(scene("l" + n + "-" + at, n + "." + at, ""))
            }
            board.shown.days.push(day("d" + n, strips))
        }
        return board
    }

    function scheduleJson(id) {
        return JSON.stringify(board)
    }

    // As the session does: a new or copied version is listed, and it is the one asked for next.
    // A new one has no days; a copy has those of the version on view.
    function addVersion(name, isCopy) {
        const next = JSON.parse(JSON.stringify(board))
        const version = { id: "v" + next.versions.length, name: name, active: next.versions.length === 0 }
        next.versions.push(version)
        next.shown = Object.assign({ days: [], unscheduled: [], templates: [] }, next.shown, version, isCopy ? {} : { days: [] })
        board = next
    }

    function editSchedule(edit) {
        const parsed = JSON.parse(edit)
        edits = edits.concat([parsed])
        const added = parsed.AddSchedule || parsed.CopySchedule
        if (added) {
            addVersion(added.name, "CopySchedule" in parsed)
        }
        if (apply) {
            apply(parsed)
        }
        return true
    }

    function selectScene(id) {
        picked = picked.concat([id])
        sceneId = id
    }

    function clearStatus() {
        status = ""
    }
}
