import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// K-23 in the window: the format problems of the screenplay (what Fountain reads other than
// meant), one at a time, in a card of the search's form over the top right of the text. The
// arrows go to the place and mark it; "Beheben" puts right the three problems with one answer
// (a cue in lower case, a second blank line, blanks at the edge), "Alle gleichen beheben" all
// of that kind; each is one step of the text's own undo history. While the card is open the
// text is checked again after typing. Without a problem it says so and stays open.
//
//  +-------------------------------------------------+
//  | Formfehler 1 von 3                      ^  v  x |
//  | Figur in Kleinschrift („ilva brandes“) · Zeile 31 |
//  | [Beheben] [Alle gleichen beheben]                |
//  +-------------------------------------------------+
Item {
    id: bar

    required property var texts
    required property var controller
    /// The text checked (ScriptDoc).
    required property var doc
    /// Shows the stretch `from` to `to` of the text selected and in view.
    required property var showText
    /// Puts `text` in place of `from` to `to` as one undo step, no typing.
    required property var putText
    /// The problems of the last check: `[{ from, to, line, kind, message, fixable }, …]`.
    property var findings: []
    /// The problem shown, -1 for none.
    property int current: -1
    /// The wait after typing before the text is checked again, in ms.
    property int restMs: 300
    readonly property var shown: current >= 0 && current < findings.length ? findings[current] : null
    /// The card opened (the search card gives way) / closed (the text takes the keys again).
    signal opened()
    signal closed()

    visible: false
    implicitWidth: Kirigami.Units.gridUnit * 30
    implicitHeight: rows.implicitHeight + 2 * pad
    readonly property int pad: Kirigami.Units.largeSpacing

    /// The problem nearest at or after the cursor, or the first.
    function nearest() {
        const pos = doc.selectionStart
        const at = findings.findIndex(f => f.from >= pos)
        return findings.length === 0 ? -1 : Math.max(at, 0)
    }

    function check() {
        findings = JSON.parse(controller.scriptLint(doc.read()))
    }

    function open() {
        if (!visible) {
            visible = true
            opened()
        }
        check()
        step(1)
        nextButton.forceActiveFocus()
    }

    function close() {
        if (!visible) {
            return
        }
        visible = false
        findings = []
        current = -1
        closed()
    }

    /// The text changed: it is checked again after the rest, the cursor stays.
    function touched() {
        if (visible) {
            rest.restart()
        }
    }

    function refresh() {
        const before = shown
        check()
        const same = before === null ? -1 : findings.findIndex(f => f.from === before.from && f.kind === before.kind)
        current = same >= 0 ? same : nearest()
    }

    /// Goes to the next problem (`direction` 1) or the one before (-1), wrapping; from the
    /// cursor when it left the one shown.
    function step(direction) {
        refresh()
        const count = findings.length
        if (count === 0) {
            return
        }
        const pos = doc.selectionStart
        const here = shown !== null && shown.from === pos
        let target
        if (here) {
            target = (current + direction + count) % count
        } else if (direction > 0) {
            target = Math.max(findings.findIndex(f => f.from >= pos), 0)
        } else {
            target = findings.map(f => f.from < pos).lastIndexOf(true)
            target = target < 0 ? count - 1 : target
        }
        show(target)
    }

    function show(index) {
        current = index
        showText(findings[index].from, findings[index].to)
    }

    /// Puts right the problem shown (all of its kind for `reach` "same") and goes on to the
    /// one now at that place.
    function fix(reach) {
        refresh()
        if (shown === null || !shown.fixable) {
            return
        }
        const place = shown.from
        const json = controller.fixLint(doc.read(), current, reach)
        if (json === "") {
            return
        }
        const change = JSON.parse(json)
        putText(change.from, change.to, change.text)
        check()
        const next = findings.findIndex(f => f.from >= place)
        if (findings.length > 0) {
            show(Math.max(next, 0))
        } else {
            current = -1
        }
    }

    // The project changed, a check switched in its dialog among it: the open card checks again.
    Connections {
        target: bar.controller
        function onProjectJsonChanged() {
            bar.touched()
        }
    }

    Timer {
        id: rest
        interval: bar.restMs
        onTriggered: bar.refresh()
    }

    // The card with its hard shadow, as Kante draws floating cards.
    KanteFloatingCard {
        anchors.fill: parent
    }

    ColumnLayout {
        id: rows
        x: bar.pad
        y: bar.pad
        width: bar.width - 2 * bar.pad
        spacing: Kirigami.Units.smallSpacing
        Keys.onEscapePressed: bar.close()

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "lintCount"
                Layout.fillWidth: true
                font.bold: true
                text: bar.findings.length === 0 ? bar.texts.t("lint.none")
                    : bar.current < 0 ? bar.texts.t("lint.total", { total: bar.findings.length })
                    : bar.texts.t("lint.count", { current: bar.current + 1, total: bar.findings.length })
            }
            KanteToolButton {
                objectName: "previousLint"
                icon.name: "go-up"
                text: bar.texts.t("lint.previous")
                display: QQC2.AbstractButton.IconOnly
                enabled: bar.findings.length > 0
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: bar.step(-1)
            }
            KanteToolButton {
                id: nextButton
                objectName: "nextLint"
                icon.name: "go-down"
                text: bar.texts.t("lint.next")
                display: QQC2.AbstractButton.IconOnly
                enabled: bar.findings.length > 0
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: bar.step(1)
            }
            KanteToolButton {
                objectName: "closeLint"
                icon.name: "window-close"
                text: bar.texts.t("lint.close")
                display: QQC2.AbstractButton.IconOnly
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: bar.close()
            }
        }

        QQC2.Label {
            objectName: "lintMessage"
            Layout.fillWidth: true
            visible: bar.shown !== null
            wrapMode: Text.Wrap
            color: KanteStyle.mutedTextColor
            text: bar.shown === null ? "" : bar.texts.t("lint.at", { problem: bar.shown.message, line: bar.shown.line })
        }

        RowLayout {
            Layout.fillWidth: true
            visible: bar.shown !== null
            spacing: Kirigami.Units.smallSpacing

            KanteButton {
                objectName: "fixOne"
                text: bar.texts.t("lint.fix")
                enabled: bar.shown !== null && bar.shown.fixable
                onClicked: bar.fix("one")
            }
            KanteButton {
                objectName: "fixSame"
                text: bar.texts.t("lint.fixSame")
                enabled: bar.shown !== null && bar.shown.fixable
                onClicked: bar.fix("same")
            }
        }
    }
}
