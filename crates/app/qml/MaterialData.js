.pragma library

// The material window's data (`materialJson` of the bridge, D-68) parsed, for every part of the
// module that reads it. A part calls `of(controller.materialJson)` in a binding: the text is
// parsed once per change and every part gets the same value.

// What a part sees without a project or a source: every list is there, and empty.
const NONE = Object.freeze({
    current: "", sources: [], filters: [], recordings: [], roles: [], scenes: [], undo: "", undo_id: ""
})

let lastJson = ""
let lastValue = NONE

function of(json) {
    if (!json) {
        return NONE
    }
    if (json !== lastJson) {
        lastValue = JSON.parse(json)
        lastJson = json
    }
    return lastValue
}

// The recordings of the filter `key` in the table's order; those of the first filter ("all")
// for a key the data does not have. The filters hold the ids, `services/` made them.
function rows(data, key) {
    const filter = data.filters.find(f => f.key === key) || data.filters[0]
    if (!filter) {
        return []
    }
    const byId = {}
    for (const recording of data.recordings) {
        byId[recording.id] = recording
    }
    return filter.ids.map(id => byId[id])
}

// The scene of the choice list with this id, or null.
function sceneOf(data, id) {
    return data.scenes.find(s => s.id === id) || null
}
