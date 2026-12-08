import QtQuick

// The cards over the text of the screenplay view: find and replace (DB-07) and the format
// check (K-23), at the top right of it, one open at a time. The one opened last closes the
// other; the open one goes to the other edge while the hit shown lies under it. A card of
// another kind (K-48) is one more entry here and in `cards`.
Item {
    id: group

    required property var texts
    required property var controller
    /// The text the cards work on (ScriptDoc) and its text area, the hits' coordinates.
    required property var doc
    required property Item area
    /// The item the cards float at the right of (the text's scroll view).
    required property Item over
    /// Shows the stretch `from` to `to` of the text selected and in view.
    required property var showText
    /// Puts `text` in place of `from` to `to` as one undo step, no typing.
    required property var putText
    readonly property alias search: search
    readonly property alias lint: lint
    readonly property var cards: [search, lint]
    /// The cards stand at the bottom right.
    property bool atBottom: false
    /// A card closed: the text takes the keys again.
    signal closed()

    z: 3

    /// A card opened: the others close.
    function opened(card) {
        cards.filter(c => c !== card && c.visible).forEach(c => c.close())
    }

    /// The open card goes to the other edge while the hit `from` to `to` lies under it, and
    /// stays where it is otherwise.
    function dodge(from, to) {
        const card = cards.find(c => c.visible)
        if (card === undefined) {
            return
        }
        const a = doc.rectOf(from)
        const b = doc.rectOf(to)
        // A hit that wraps covers its first line up to the text's right edge.
        const right = b.y > a.y ? area.width : b.x
        const p = area.mapToItem(card, a.x, a.y)
        const hit = Qt.rect(p.x, p.y, Math.max(right - a.x, 1), a.height)
        const under = hit.x < card.width && hit.x + hit.width > 0
            && hit.y < card.height && hit.y + hit.height > 0
        if (under) {
            atBottom = !atBottom
        }
    }

    ScriptSearch {
        id: search
        objectName: "scriptSearch"
        over: group.over
        atBottom: group.atBottom
        texts: group.texts
        controller: group.controller
        doc: group.doc
        showText: group.showText
        putText: group.putText
        onOpened: group.opened(search)
        onClosed: group.closed()
    }

    ScriptLint {
        id: lint
        objectName: "scriptLint"
        over: group.over
        atBottom: group.atBottom
        texts: group.texts
        controller: group.controller
        doc: group.doc
        showText: group.showText
        putText: group.putText
        onOpened: group.opened(lint)
        onClosed: group.closed()
    }
}
