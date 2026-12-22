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
