import QtQuick
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData
import "LayerData.js" as LayerData

// A locked layer shows a small lock with its name ("Set gesperrt"), so a plan that does not react
// is not a mystery (D-50). A click opens the layers' list. The badges stand in rows at the left,
// wrapping within `maxWidth` (the stack's width in the plan's free area); one wider than that
// shortens its name.
Flow {
    id: locks

    required property var texts
    required property var controller
    /// The most a row may take.
    property real maxWidth: Infinity

    /// The layers that are locked, in the order of the list.
    readonly property var locked: {
        const names = ChoiceData.of(controller.choicesJson).layer
        const state = LayerData.locks(controller.locksJson)
        return names.filter(n => state[n] === true)
    }

    signal clicked()

    spacing: Kirigami.Units.smallSpacing
    width: maxWidth
    visible: locked.length > 0

    Repeater {
        model: locks.locked

        delegate: KanteCard {
            id: badge
            required property string modelData
            objectName: "lockBadge_" + modelData
            implicitWidth: button.implicitWidth + Kirigami.Units.smallSpacing * 2
            implicitHeight: button.implicitHeight + Kirigami.Units.smallSpacing * 2
            width: Math.min(implicitWidth, locks.maxWidth)

            KanteButton {
                id: button
                objectName: "lockBadgeButton_" + badge.modelData
                anchors.centerIn: parent
                width: Math.max(0, Math.min(implicitWidth, badge.width - Kirigami.Units.smallSpacing * 2))
                emphasis: KanteButton.Emphasis.Quiet
                size: KanteButton.Size.Small
                icon.name: "object-locked"
                text: locks.texts.t("layer.lockedBadge", { layer: locks.texts.t("layer." + badge.modelData) })
                onClicked: locks.clicked()
            }
        }
    }
}
