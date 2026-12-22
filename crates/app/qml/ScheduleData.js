.pragma library

// The rows of the schedule's two lists, made from `scheduleJson`, and the arithmetic of a move.
// A row is `{ key, kind, day, at, payload }`: `day` is "" for a scene on no day, `payload` the
// JSON of what the row shows.

function row(key, kind, day, at, data) {
    return { key: key, kind: kind, day: day, at: at, payload: JSON.stringify(data) }
}

// A move or break has no id: it is known by its day and its count there.
function stripKey(strip, day, notes) {
    return strip.kind === "scene" ? "scene:" + strip.scene : strip.kind + ":" + day + ":" + notes
}

// Each day's head, its strips and, without any, a row to drop on.
function dayRows(view) {
    const rows = []
    for (const [n, day] of (view ? view.days : []).entries()) {
        const head = Object.assign({ n: n + 1 }, day)
        delete head.strips
        rows.push(row("day:" + day.id, "day", day.id, n, head))

        let notes = 0
        for (const [at, strip] of day.strips.entries()) {
            notes += strip.kind === "scene" ? 0 : 1
            rows.push(row(stripKey(strip, day.id, notes), strip.kind, day.id, at, strip))
        }
        if (day.strips.length === 0) {
            rows.push(row("empty:" + day.id, "empty", day.id, 0, {}))
        }
    }
    return rows
}

// The scenes on no day.
function openRows(view) {
    return (view ? view.unscheduled : []).map((strip, at) => row("scene:" + strip.scene, "scene", "", at, strip))
}

// Where a strip dropped before the `insert`th one stands afterwards: the edit counts without
// the moved strip, so below its own place in its own day it is one less.
function landing(source, day, insert) {
    return source.day === day && insert > source.at ? insert - 1 : insert
}
