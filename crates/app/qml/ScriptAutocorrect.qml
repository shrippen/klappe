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
    required property var flow

    // Typed key by key from `since` on: the last key left the source as `left`, ending at
    // `upTo`. A paste, a jump, Backspace or undo makes the next key differ from that.
    property int since: 0
    property int upTo: -1
    property string left: ""

    /// The `{ from, put }` that corrects what `typed`, ending at `end` of `text`, finished.
    /// `known` is the `since` of a key asked about before.
    function find(text, end, typed, known) {
        since = known !== undefined ? known : _begins(text, end - typed.length, end)
        const found = controller.scriptCorrect(text, end, typed, since)
        // Asked only with a finding: whether the line is a cue takes the whole text read.
        const dropped = found === "" || _isCue(text, end - typed.length, typed)
        const done = dropped ? null : JSON.parse(found)

        left = done ? text.slice(0, done.from) + done.put + text.slice(end) : text
        upTo = done ? done.from + done.put.length : end
        return done
    }

    /// Whether nothing is to correct on the line of the key `typed` at `at`: Tab made it a
    /// cue, or it is a cue or heading where a small letter turns to a capital right behind
    /// the key (DB-01).
    function _isCue(text, at, typed) {
        const line = text.slice(0, at).split("\n").length - 1
        if (line === flow.pendingLine && flow.pendingKind === flow.letters.character) {
            return true
        }
        return typed !== typed.toUpperCase() && flow.capsOf(text, line) !== ""
    }

    /// Where the typing began that the key from `at` to `end` of `text` belongs to.
    function _begins(text, at, end) {
        const goesOn = at === upTo && text.slice(0, at) + text.slice(end) === left
        return goesOn ? since : at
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
            return { at: at, text: text, since: since, found: null }
        }

        return { at: at, text: text, since: since, found: found,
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
