import QtQuick

// Stands in for `ScriptTools` with a history and a keyboard (tst_autocorrect.qml): `typed` is
// what the next change of the text was typed with, "" for a paste.
HistoryTools {
    property string typed: ""

    function takeTyped() {
        const key = typed
        typed = ""
        return key
    }
}
