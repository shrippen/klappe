import QtQuick

// The element flow of the screenplay editor (Lastenheft, Anhang A): Enter at the end of an
// element opens the next one, Tab turns an empty line into another, and headings and cues turn
// to capitals as they are typed (DB-01). The rules are `script/`'s (`enterStep`, `tabStep`,
// `typedCaps`); this only moves the cursor and the text.
//
//   before Enter           after Enter
//   INT. SAAL▌             INT. SAAL
//                          (blank line)
//                          ▌            ← pending: an action line, set as one until the
//                                         cursor leaves it; Tab makes it a cue
QtObject {
    id: flow

    required property var doc
    required property var controller
    /// The line Enter or Tab made an element, and its kind (a letter of `scriptKinds`); -1 for
    /// none.
    property int pendingLine: -1
    property string pendingKind: ""
    /// The kinds `scriptKinds` gave for the text last, as the editor shows them.
    property string shown: ""
    /// The same as the reader sees them, before the pending line is set as its element.
    property string readKinds: ""
    /// The letter of each kind by its name, as `scriptLooks` gives them.
    readonly property var letters: JSON.parse(controller.scriptLooks()).letters

    /// The choices under the cursor line (`scriptSuggest`: `{ from, options, finishes, kind, gap }`),
    /// null for none, and the one marked. Dismissed (Esc) for the text it was dismissed on.
    property var suggestions: null
    property int suggestSel: 0
    property var dismissedText: null

    /// The lines of the text now; read again each time, as a binding lags behind an edit.
    function rows() {
        return doc.read().split("\n")
    }

    /// The pending line changed: the editor shows the lines anew.
    signal pendingMoved()

    function cursorLine() {
        return doc.read().slice(0, doc.cursor).split("\n").length - 1
    }

    /// `kinds` with the pending line as its element while the reader sees it as plain: an empty
    /// line, or prose on one meant as cue, parenthetical or dialogue.
    function withPending(kinds) {
        readKinds = kinds
        if (pendingLine < 0 || pendingLine >= kinds.length) {
            return kinds
        }
        const read = kinds[pendingLine]
        const plain = read === letters.blank || read === letters.action
        const heading = pendingKind === letters.heading && (rows()[pendingLine] || "").trim() !== ""
        if (!plain || heading) {
            return kinds
        }
        return kinds.slice(0, pendingLine) + pendingKind + kinds.slice(pendingLine + 1)
    }

    /// The cursor left the pending line: it is what the reader says.
    function leaveIfMoved() {
        if (pendingLine < 0 || cursorLine() === pendingLine) {
            return false
        }
        pendingLine = -1
        pendingMoved()
        return true
    }

    function setPending(line, kind) {
        pendingLine = line
        pendingKind = kind
        pendingMoved()
    }

    /// Enter; false leaves the plain line break to the text area, also over a selection, which
    /// it replaces.
    function enter() {
        if (doc.selectedText !== "") {
            return false
        }
        // Unmarked choices wait for Down, Tab or a click.
        if (suggestions && suggestSel >= 0) {
            return acceptSuggest()
        }
        const all = rows()
        const line = cursorLine()
        const start = doc.lineStart(line)
        const text = all[line]
        const below = line + 1 < all.length ? all[line + 1] : ""
        const above = all.slice(0, line).join("\n")
        const step = JSON.parse(controller.enterStep(text, doc.cursor - start, shown[line] || letters.action, below, above, shown.slice(0, line)))

        switch (step.step) {
        case "retag":
            tab()
            return true
        case "below":
            doc.setCursor(start + text.length + 1 + below.length)
            return true
        case "next":
            openAfter(line, start + text.length, step)
            return true
        case "split":
            doc.replace(start, start + text.length, step.text)
            doc.setCursor(start + step.col)
            return true
        }
        return false
    }

    /// The next element after the end of `line`, after a blank line if the gap asks for one.
    function openAfter(line, end, step) {
        const breaks = step.gap === "blank" ? "\n\n" : "\n"
        doc.insert(end, breaks)
        doc.setCursor(end + breaks.length)
        setPending(line + breaks.length, step.kind)
    }

    /// What Tab makes of the cursor line (`tabStep`: `{ kind, text, col }`); null for nothing.
    function tabFound(line, text) {
        const kind = line === pendingLine ? pendingKind : (shown[line] || letters.action)
        const found = controller.tabStep(text, kind)
        return found === "" ? null : JSON.parse(found)
    }

    /// Tab on an empty line changes its element; the line takes the text Tab gives it (`()`).
    function tab() {
        if (suggestions) {
            acceptSuggest()
            return
        }
        const line = cursorLine()
        const text = rows()[line]
        const step = tabFound(line, text)
        if (!step) {
            return
        }

        applyTab(line, text, step)
    }

    function applyTab(line, text, step) {
        const start = doc.lineStart(line)
        doc.replace(start, start + text.length, step.text)
        doc.setCursor(start + step.col)
        setPending(line, step.kind)
    }

    /// `(` at the start of a speech (an empty dialogue line) is Tab's way to the parenthetical;
    /// false leaves the character to the text area, also over a selection, which it replaces.
    function openParen() {
        if (suggestions || doc.selectedText !== "") {
            return false
        }
        const line = cursorLine()
        const text = rows()[line]
        const step = tabFound(line, text)
        if (!step || step.kind !== letters.parenthetical) {
            return false
        }

        applyTab(line, text, step)
        return true
    }

    /// The choices for the end of the cursor line; null while the cursor is elsewhere, a selection
    /// is made, the editor has no focus or Esc closed them for this text.
    function findSuggest() {
        if (!doc.focused || doc.selectedText !== "" || doc.read() === dismissedText) {
            return null
        }
        const line = cursorLine()
        const text = rows()[line]
        if (doc.cursor !== doc.lineStart(line) + text.length) {
            return null
        }

        const pending = line === pendingLine ? pendingKind : ""
        const found = controller.scriptSuggest(doc.read(), line, readKinds[line] || letters.action, pending)
        return found === "" ? null : JSON.parse(found)
    }

    /// Shows what `findSuggest` finds; the first choice is marked anew when the choices change.
    function updateSuggest() {
        const found = findSuggest()
        if (JSON.stringify(found) === JSON.stringify(suggestions)) {
            return
        }
        suggestions = found
        suggestSel = found && found.sel !== undefined ? found.sel : 0
    }

    function moveSuggest(delta) {
        suggestSel = Math.max(0, Math.min(suggestions.options.length - 1, suggestSel + delta))
    }

    function dismissSuggest() {
        dismissedText = doc.read()
        suggestions = null
    }

    /// Puts the marked choice in place of the typed part of the line. One that ends the element
    /// (a time of day, a name, an extension) goes on to the next at once, as Enter would, unless
    /// text stands below.
    function acceptSuggest() {
        const open = suggestions
        suggestions = null
        if (!open) {
            return false
        }

        const line = cursorLine()
        const all = rows()
        const start = doc.lineStart(line)
        const choice = open.options[Math.max(0, suggestSel)]
        doc.replace(start + open.from, start + all[line].length, choice)
        const end = start + open.from + choice.length
        doc.setCursor(end)

        const below = line + 1 < all.length ? all[line + 1] : ""
        if (open.finishes && below.trim() === "") {
            openAfter(line, end, open)
        }
        return true
    }

    /// Line `line` of `text` in the capitals of a heading or cue; "" where it stays.
    function capsOf(text, line) {
        // A pending heading takes capitals once it is one (`INT.`), not while it may be prose.
        const pending = line === pendingLine && pendingKind !== letters.heading ? pendingKind : ""
        return controller.typedCaps(text, line, pending)
    }

    /// The cursor line in capitals if it is a heading or cue; true when it changed the text.
    function capitalize() {
        const line = cursorLine()
        const caps = capsOf(doc.read(), line)
        if (caps === "") {
            return false
        }

        const at = doc.cursor
        const start = doc.lineStart(line)
        doc.replace(start, start + rows()[line].length, caps)
        doc.setCursor(at)
        return true
    }
}
