.pragma library

// The state of the plan's layers (`layersJson`, `locksJson` and `fadesJson` of the bridge) parsed,
// for every page that reads it. Pages call `shown(controller.layersJson)`, `locks(...)` or
// `fades(...)` in a binding: the text is parsed once per change, not once per page, and no
// text is the empty map, as without a project: every layer shown, unlocked and at full strength.
// A map goes from the layer's name to its state.

const NONE = Object.freeze({})

function reader() {
    let lastJson = ""
    let lastValue = NONE

    return json => {
        if (!json) {
            return NONE
        }
        if (json !== lastJson) {
            lastValue = JSON.parse(json)
            lastJson = json
        }
        return lastValue
    }
}

const readShown = reader()
const readLocks = reader()
const readFades = reader()

function shown(json) {
    return readShown(json)
}

function locks(json) {
    return readLocks(json)
}

function fades(json) {
    return readFades(json)
}
