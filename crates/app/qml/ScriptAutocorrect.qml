import QtQuick

// Autocorrect while typing (K-25): what `script/` corrects is put in as a step of the history
// of its own (`ScriptDoc.correct`), so Ctrl+Z gives back what was typed. Only typed characters
// come here (`keyed` of ScriptDoc), never a paste, an import or an assistant's change.
//
//   "DIe "  typed    ─►  "Die "    Ctrl+Z  ─►  "DIe "
QtObject {
    id: part

    required property var doc
    required property var controller

    /// Corrects what `typed`, ending at source position `end`, finished.
    function typed(end, typed) {
        const found = controller.scriptCorrect(doc.read(), end, typed)
        if (found !== "") {
            apply(JSON.parse(found), end)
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
        apply({ from: done.from, put: done.put.slice(0, -1) }, at)
    }

    /// Puts `done.put` from `done.from` to `end`, the cursor behind it.
    function apply(done, end) {
        doc.correct(done.from, end, done.put)
        doc.setCursor(done.from + done.put.length)
    }
}
