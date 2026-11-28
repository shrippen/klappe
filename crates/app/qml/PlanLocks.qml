import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// A locked layer shows a small lock with its name at the plan's top edge ("Set gesperrt"), so
// a plan that does not react is not a mystery (D-50). A click opens the layers' list.
Row {
    id: locks

    required property var texts
    required property var controller

    /// The layers that are locked, in the order of the list.
    readonly property var locked: {
        const names = controller.choicesJson ? (JSON.parse(controller.choicesJson).layer || []) : []
        const state = controller.locksJson ? JSON.parse(controller.locksJson) : ({})
        return names.filter(n => state[n] === true)
    }

    signal clicked()

    spacing: Kirigami.Units.smallSpacing
    visible: locked.length > 0

    Repeater {
        model: locks.locked

        delegate: KanteCard {
            id: badge
            required property string modelData
            objectName: "lockBadge_" + modelData
            implicitWidth: button.implicitWidth + Kirigami.Units.smallSpacing * 2
            implicitHeight: button.implicitHeight + Kirigami.Units.smallSpacing * 2

            KanteButton {
                id: button
                objectName: "lockBadgeButton_" + badge.modelData
                anchors.centerIn: parent
                emphasis: KanteButton.Emphasis.Quiet
                size: KanteButton.Size.Small
                icon.name: "object-locked"
                text: locks.texts.t("layer.lockedBadge", { layer: locks.texts.t("layer." + badge.modelData) })
                onClicked: locks.clicked()
            }
        }
    }
}
