import QtQuick

// Autocorrect while typing (K-25): what `script/` corrects is put in as a step of the history
// of its own, so Ctrl+Z gives back what was typed. Only typed characters come here (`typed` of
// ScriptDoc), never a paste, an import or an assistant's change.
//
//   "DIe "  typed    ─►  "Die "    Ctrl+Z  ─►  "DIe "
QtObject {
    id: part

    required property var doc
    required property var controller
    /// The last correction, `{ text, cursor }` as it left them: its undo puts the cursor back.
    property var _last: null

    /// Corrects what `typed`, ending at source position `end`, finished.
    function typed(end, typed) {
        const found = controller.scriptCorrect(doc.read(), end, typed)
        if (found !== "") {
            apply(JSON.parse(found), end, typed.length)
        }
    }

    /// The cursor is about to leave its line with Enter: what that line ends is corrected.
    function enter() {
        if (doc.selectedText !== "") {
            return
        }
        const at = doc.cursor
        const text = doc.read()
        const found = controller.scriptCorrect(text.slice(0, at) + "\n" + text.slice(at), at + 1, "\n")
        if (found === "") {
            return
        }

        const done = JSON.parse(found)
        apply({ from: done.from, put: done.put.slice(0, -1) }, at, 0)
    }

    /// Puts `done.put` from `done.from` to `end`; `typed` characters before `end` are the last.
    function apply(done, end, typed) {
        doc.seal()
        doc.replace(done.from, end, done.put)
        doc.seal()
        const cursor = done.from + done.put.length
        doc.setCursor(cursor)
        _last = { text: doc.read(), cursor: end }
    }

    /// The source position the cursor goes to after an undo of `before`, `at` otherwise: behind
    /// the typed character again, not where the step's change ends.
    function cursorAfterUndo(before, at) {
        const last = _last
        _last = null

        return last && at >= 0 && last.text === before ? last.cursor : at
    }
}
