import QtQuick

// Autocorrect while typing (K-25): what `script/` corrects is a step of the history of its
// own, so Ctrl+Z gives back what was typed. `ScriptDoc` asks `find` for typed characters only,
// never for a paste, an import or an assistant's change. A key is
// asked about before it is drawn (`guess`), so key and correction are drawn once.
//
//   "DIe "  typed    ─►  "Die "    Ctrl+Z  ─►  "DIe "
QtObject {
    id: part

    required property var doc
    required property var controller

    /// The `{ from, put }` that corrects what `typed`, ending at `end` of `text`, finished.
    function find(text, end, typed) {
        const found = controller.scriptCorrect(text, end, typed)
        return found === "" ? null : JSON.parse(found)
    }

    /// What to correct once `typed` stands at `at` of `source`; null for a line break.
    ///
    /// `text` is the source with the key in it, `found` what `find` says about that. Where
    /// something is found: `corrected` the source afterwards, `instead` what goes into the area
    /// in place of the key, `steps` what the history gets.
    function guess(source, at, typed) {
        if (typed.indexOf("\n") >= 0) {
            return null
        }
        const text = source.slice(0, at) + typed + source.slice(at)
        const end = at + typed.length
        const found = find(text, end, typed)
        if (!found) {
            return { at: at, text: text, found: null }
        }

        return { at: at, text: text, found: found,
                 corrected: text.slice(0, found.from) + found.put + text.slice(end),
                 instead: typed.slice(0, Math.max(found.from - at, 0)) + found.put,
                 steps: [{ at: at, removed: "", put: typed },
                         { at: found.from, removed: text.slice(found.from, end), put: found.put }] }
    }

    /// The cursor is about to leave its line with Enter: what that line ends is corrected.
    function enter() {
        if (doc.selectedText !== "") {
            return
        }
        const at = doc.cursor
        const text = doc.read()
        const done = find(text.slice(0, at) + "\n" + text.slice(at), at + 1, "\n")
        if (done) {
            apply({ from: done.from, put: done.put.slice(0, -1) }, at)
        }
    }

    /// Puts `done.put` from `done.from` to `end`, the cursor behind it.
    function apply(done, end) {
        doc.correct(done.from, end, done.put)
        doc.setCursor(done.from + done.put.length)
    }
}
