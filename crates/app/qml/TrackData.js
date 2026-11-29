.pragma library

// The timeline's tracks (`tracksJson` of the bridge) parsed, for every page that reads them.
// Pages call `of(controller.tracksJson)` in a binding: the text is parsed once per change, not
// once per page, and no text is the empty list, as without a project.

const NONE = Object.freeze([])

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
