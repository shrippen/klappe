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

// Brings `model` to `rows` by key, so a row on screen stays what it is and the list its place.
function sync(model, rows) {
    const wanted = new Set(rows.map(r => r.key))
    for (let i = model.count - 1; i >= 0; i--) {
        if (!wanted.has(model.get(i).key)) {
            model.remove(i)
        }
    }

    rows.forEach((next, i) => {
        let from = i
        while (from < model.count && model.get(from).key !== next.key) {
            from++
        }
        if (from >= model.count) {
            model.insert(i, next)
            return
        }
        if (from !== i) {
            model.move(from, i, 1)
        }
        for (const name in next) {
            if (model.get(i)[name] !== next[name]) {
                model.setProperty(i, name, next[name])
            }
        }
    })
}

// Where a strip dropped before the `insert`th one stands afterwards: the edit counts without
// the moved strip, so below its own place in its own day it is one less.
function landing(source, day, insert) {
    return source.day === day && insert > source.at ? insert - 1 : insert
}
