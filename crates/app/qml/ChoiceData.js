.pragma library

// The plan's choice lists (`choicesJson` of the bridge) parsed, for every page that reads them.
// Pages call `of(controller.choicesJson)` in a binding: the text is parsed once per change, not
// once per page, and a list the text lacks is the empty one, as without a project.

// What a page sees without a project: every list the pages read is there, and empty.
const NONE = Object.freeze({
    figure: [], object: [], camera: { bodies: [], lens_sets: [] }, cameras: [], light: [],
    lightKind: [], color: [], dash: [], fill: [], pose: [], arrival: [], departure: [],
    rig: [], curve: [], size: [], angle: [], movement: [], layer: [], fade: [], grid: [],
    axis: null, template: [], venue: [], doorSide: [], hinge: [], language: [], words: [],
    numbering: [], lookCategory: [], roleSize: [], gender: [], locationKind: [], optics: [],
    fieldLevel: [], fieldKind: []
})

let lastJson = ""
let lastValue = NONE

function of(json) {
    if (!json) {
        return NONE
    }
    if (json !== lastJson) {
        lastValue = Object.assign({}, NONE, JSON.parse(json))
        lastJson = json
    }
    return lastValue
}
