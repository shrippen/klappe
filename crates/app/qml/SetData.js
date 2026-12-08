.pragma library

// The data from the set (`fromSetJson`, `fromSetConfigJson` of the bridge) parsed, for the
// pages that show it. Like `ProjectData.of`, each text is parsed once per change.

// What a page sees without data from the set: every list is there, and empty.
const NO_VIEW = Object.freeze({ present: false, shots: [], days: [], suggestions: [], faults: [] })
const NO_CONFIG = Object.freeze({ present: false, fields: [], lenses: [], filters: [], gone: [], faults: [] })

const cache = {}

function parsed(key, json, none) {
    if (!json) {
        return none
    }
    if (!cache[key] || cache[key].json !== json) {
        cache[key] = { json: json, value: JSON.parse(json) }
    }
    return cache[key].value
}

function view(json) {
    return parsed("view", json, NO_VIEW)
}

function config(json) {
    return parsed("config", json, NO_CONFIG)
}

// What the set recorded for shot `id`; null when it recorded nothing.
function shotOf(viewValue, id) {
    return viewValue.shots.find(s => s.shot_id === id) || null
}

// The checklist points of shot `id` that the set says are done and the plan does not.
function suggestionsOf(viewValue, id) {
    return viewValue.suggestions.filter(s => s.shot_id === id)
}

// Keeps a ListModel equal to `wanted` (`[{ key, ... }]`) in place: a row of a key still there
// takes the new values and stays the same object, so a click on one of its controls survives
// the new list every change makes; gone rows leave, new ones come in, the order becomes
// `wanted`'s. Values must be strings, numbers or booleans: a list becomes a model of its own.
function follow(rows, wanted) {
    for (let i = rows.count - 1; i >= 0; i--) {
        if (!wanted.some(w => w.key === rows.get(i).key)) {
            rows.remove(i)
        }
    }

    wanted.forEach((w, i) => {
        let at = -1
        for (let j = i; j < rows.count; j++) {
            if (rows.get(j).key === w.key) {
                at = j
                break
            }
        }
        if (at < 0) {
            rows.insert(i, w)
            return
        }
        if (at > i) {
            rows.move(at, i, 1)
        }
        rows.set(i, w)
    })
}
