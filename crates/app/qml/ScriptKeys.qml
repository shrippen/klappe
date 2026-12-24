import QtQuick

// The keys of the screenplay's text that are not typing: the element flow (Enter, Tab, the
// choices), the text's own undo, copy and cut as Fountain, and the emphasis keys. One call,
// `pressed`, per key press; the view (ScreenplayView) hands it what the text area gets.
// No size: it only holds the functions.
Item {
    id: part

    /// The screenplay view: its undo, the marks, the autocorrect and the clipboard.
    required property var editor
    /// The text seam (ScriptDoc).
    required property var doc
    /// The element flow (ScriptFlow).
    required property var flow

    visible: false
    width: 0
    height: 0

    /// Up, Down and Esc while the choices are open (Enter and Tab take one: `flow`).
    function suggestKey(event) {
        const moves = { [Qt.Key_Down]: 1, [Qt.Key_Up]: -1 }
        if (event.key === Qt.Key_Escape) {
            part.flow.dismissSuggest()
        } else if (event.key in moves) {
            part.flow.moveSuggest(moves[event.key])
        } else {
            return false
        }
        return true
    }

    /// The keys of the text that are not typing: the element flow, the search, the text's undo.
    function pressed(event) {
        // The pad's Enter comes with the keypad modifier; it is a plain Enter all the same.
        const plain = (event.modifiers & ~Qt.KeypadModifier) === Qt.NoModifier
        if (plain && part.flow.suggestions && suggestKey(event)) {
            event.accepted = true
            return
        }
        const enter = event.key === Qt.Key_Return || event.key === Qt.Key_Enter
        if (plain && enter) {
            event.accepted = enterKey()
            return
        }
        if (event.text === "(" && !(event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) {
            event.accepted = part.flow.openParen()
            return
        }
        event.accepted = true
        if (plain && event.key === Qt.Key_Tab) {
            part.flow.tab()
        } else if (event.matches(StandardKey.Undo)) {
            part.editor.undoText()
        } else if (event.matches(StandardKey.Redo)) {
            part.editor.redoText()
        } else if (!clipboardKey(event) && !emphasisKey(event)) {
            event.accepted = false
        }
    }

    /// Enter: what the line ends is corrected first (K-25), then the element flow.
    function enterKey() {
        if (!part.flow.suggestions) {
            part.editor.autocorrect.enter()
        }
        return part.flow.enter()
    }

    /// Ctrl+B, Ctrl+I and Ctrl+U; false for another key.
    function emphasisKey(event) {
        const marks = [[StandardKey.Bold, "bold"], [StandardKey.Italic, "italic"],
                       [StandardKey.Underline, "underline"]]
        const found = marks.find(m => event.matches(m[0]))
        if (found) {
            part.editor.toggleMark(found[1])
        }
        return found !== undefined
    }

    /// Ctrl+C and Ctrl+X: the Fountain of the selection goes on the clipboard, as the text area
    /// would copy what it shows; false for another key, or without a selection.
    function clipboardKey(event) {
        const cut = event.matches(StandardKey.Cut)
        if ((!cut && !event.matches(StandardKey.Copy)) || !part.editor.copySelection()) {
            return false
        }
        if (cut) {
            part.doc.cutSelection()
        }
        return true
    }
}
