import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The card of a search through the text (find and replace, the format check): it floats over
// the top right of the text, so it takes no row from the layout switch, and goes to the bottom
// right while the hit shown lies under it. Its header holds what the card puts first (`lead`),
// the arrows to the hit before and after and the button that closes it; the rows below are
// the card's own. Only one card of the screenplay view is open: the view closes the others
// when one reports `opened()`. The card leaves the stepping to its user and gives it the
// wrap at the end of the hits.
//
//  +--------------------------------------------+
//  | lead ...                            ^  v  x |
//  | the card's rows                              |
//  +--------------------------------------------+
Item {
    id: card

    /// The item the card floats at the right of (the text's scroll view); the card's parent
    /// fills the same frame, so both share one coordinate system.
    required property Item over
    /// The card stands at the bottom right (a hit lies under it at the top).
    property bool atBottom: false
    /// The tooltip and name of the arrows and of the button that closes the card.
    required property string previousText
    required property string nextText
    required property string closeText
    /// The names the tests and the assistant know the buttons by.
    required property string previousName
    required property string nextName
    required property string closeName
    /// The arrows can be pressed (there are hits to go to).
    property bool canStep: true
    /// The card has arrows at all; one that has no hits to step through (go to) hides them.
    property bool stepping: true
    /// Esc closes the card from every item in it, not only from the fields that say so.
    property bool escapeCloses: false
    /// The share of the text's width the card takes.
    readonly property real share: 0.6
    readonly property int pad: Kirigami.Units.largeSpacing
    /// What goes first in the header, left of the arrows.
    property alias lead: leadRow.data
    /// The rows below the header.
    default property alias body: rows.data
    readonly property alias nextButton: nextButton
    /// The card was shown / the arrow to the next (1) or the one before (-1) was pressed / the
    /// button that closes it was pressed or Esc.
    signal opened()
    signal stepped(int direction)
    signal closeRequested()

    visible: false
    z: 3
    x: over.x + over.width - width - pad
    y: atBottom ? parent.height - height - pad : pad
    width: Math.min(over.width - 2 * pad, Math.max(Kirigami.Units.gridUnit * 30, over.width * share))
    implicitHeight: rows.implicitHeight + 2 * pad
    onVisibleChanged: if (visible) { opened() }

    /// The first of the `starts` of the hits at or after `at`, wrapping to the first; -1
    /// without hits.
    function nextFrom(starts, at) {
        const i = starts.findIndex(s => s >= at)
        return starts.length === 0 ? -1 : Math.max(i, 0)
    }

    /// The last of the `starts` before `at`, wrapping to the last; -1 without hits.
    function previousFrom(starts, at) {
        let i = -1
        starts.forEach((s, n) => { if (s < at) { i = n } })
        return starts.length === 0 ? -1 : (i < 0 ? starts.length - 1 : i)
    }

    // The card with its hard shadow, as Kante draws floating cards.
    KanteFloatingCard {
        anchors.fill: parent
    }

    ColumnLayout {
        id: rows
        x: card.pad
        y: card.pad
        width: card.width - 2 * card.pad
        spacing: Kirigami.Units.smallSpacing
        Keys.enabled: card.escapeCloses
        Keys.onEscapePressed: card.closeRequested()

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            RowLayout {
                id: leadRow
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing
            }
            KanteToolButton {
                objectName: card.previousName
                visible: card.stepping
                icon.name: "go-up"
                text: card.previousText
                display: QQC2.AbstractButton.IconOnly
                enabled: card.canStep
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.stepped(-1)
            }
            KanteToolButton {
                id: nextButton
                objectName: card.nextName
                visible: card.stepping
                icon.name: "go-down"
                text: card.nextText
                display: QQC2.AbstractButton.IconOnly
                enabled: card.canStep
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.stepped(1)
            }
            KanteToolButton {
                objectName: card.closeName
                icon.name: "window-close"
                text: card.closeText
                display: QQC2.AbstractButton.IconOnly
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: card.closeRequested()
            }
        }
    }
}
