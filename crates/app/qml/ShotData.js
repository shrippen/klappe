.pragma library

// The shot list (`shotsJson` and `shotsShootingJson` of the bridge) parsed, for every page that
// reads it. Pages call `of(controller.shotsJson)` (cut order) or `ofShooting(...)` in a binding:
// the text is parsed once per change, not once per page, and no text is the empty list, as
// without a project. The selected shot is looked up once, in Main.qml, and handed down.

const NONE = Object.freeze([])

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

const readCut = reader()
const readShooting = reader()

function of(json) {
    return readCut(json)
}

function ofShooting(json) {
    return readShooting(json)
}
