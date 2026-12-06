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

// The keys the plan's window shortcuts use (PlanKeys: F2, Enter, Delete, R, G, Ctrl+D); a row or
// the fields' card keeps them for itself, so they do not reach the plan.
const planKeys = [Qt.Key_F2, Qt.Key_Return, Qt.Key_Enter, Qt.Key_Delete, Qt.Key_R, Qt.Key_G]

function keepsPlanKey(event) {
    const duplicate = event.key === Qt.Key_D && (event.modifiers & Qt.ControlModifier)
    return planKeys.indexOf(event.key) >= 0 || duplicate
}

// The lens of a shot at its start as text, a span for a zoom (LH-33); `texts` is the catalogue.
function lensLabel(texts, row) {
    if (row.lens_to_mm === null) {
        return texts.t("camera.lensValue", { lens: texts.num(row.lens_mm, 1) })
    }
    return texts.t("shot.lensSpan", { from: texts.num(row.lens_mm, 1), to: texts.num(row.lens_to_mm, 1) })
}
