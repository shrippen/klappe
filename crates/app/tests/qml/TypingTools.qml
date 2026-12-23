import QtQuick

// Stands in for `ScriptTools` with a history and a keyboard (tst_autocorrect.qml): `typed` is
// what the next change of the text was typed with, "" for a paste.
HistoryTools {
    property string typed: ""
    property var taken: []

    function takeTyped() {
        const key = typed
        typed = ""
        return key
    }

    function record(at, removed, put) {
        steps.push({ at: at, removed: removed, put: put })
        taken = []
    }

    function undo() {
        const last = steps.pop()
        if (!last) {
            return null
        }
        taken.push(last)
        return { at: last.at, removed: last.put, put: last.removed }
    }

    function redo() {
        const next = taken.pop()
        if (!next) {
            return null
        }
        steps.push(next)
        return next
    }
}
