import QtQuick

// Stands in for `ScriptTools` with a history (tst_screenplayassistant.qml): it records each
// change and gives back the change that takes the last one back, as the native one does.
StubTools {
    property var steps: []
    property int seals: 0

    function record(at, removed, put) {
        steps.push({ at: at, removed: removed, put: put })
    }

    function seal() {
        seals += 1
    }

    function undo() {
        undos += 1
        const last = steps.pop()
        return last ? { at: last.at, removed: last.put, put: last.removed } : null
    }
}
