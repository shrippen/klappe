.pragma library

// What the bridge says of the selected element (`describe(selectedKey)`), parsed. The selection
// card asks once and gives the description to its sections; a section used alone asks itself.
// A binding on `describe(controller)` follows the key and the session revision: every edit
// raises it, and the plan may not change (a drag ends as previewed), so the key alone would not
// tell new values. Nothing selected, or a key the bridge describes as another kind: `{}`.

const NONE = Object.freeze({})

function describe(controller) {
    const key = controller.selectedKey
    controller.sessionRevision
    if (!key) {
        return NONE
    }
    const d = JSON.parse(controller.describe(key))
    return key.indexOf(d.kind + ":") === 0 ? d : NONE
}
