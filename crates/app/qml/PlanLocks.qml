import QtQuick
import org.kde.kirigami as Kirigami
import Kante

// A locked layer shows a small lock with its name at the plan's top edge ("Set gesperrt"), so
// a plan that does not react is not a mystery (D-50). A click opens the layers' list. The badges
// stand in a row, wrapping to a second one when `maxWidth` (the plan's free area) is too narrow.
Flow {
    id: locks

    required property var texts
    required property var controller
    /// The most the badges may take; they wrap before they get wider.
    property real maxWidth: Infinity

    /// The layers that are locked, in the order of the list.
    readonly property var locked: {
        const names = controller.choicesJson ? (JSON.parse(controller.choicesJson).layer || []) : []
        const state = controller.locksJson ? JSON.parse(controller.locksJson) : ({})
        return names.filter(n => state[n] === true)
    }
    /// The width the badges take in one row.
    property real natural: 0

    signal clicked()

    function measure() {
        let sum = 0
        for (let i = 0; i < badges.count; i++) {
            const badge = badges.itemAt(i)
            sum += badge ? badge.implicitWidth + (i > 0 ? spacing : 0) : 0
        }
        natural = sum
    }

    spacing: Kirigami.Units.smallSpacing
    width: Math.min(natural, Math.max(0, maxWidth))
    visible: locked.length > 0

    Repeater {
        id: badges
        model: locks.locked
        onItemAdded: locks.measure()
        onItemRemoved: locks.measure()

        delegate: KanteCard {
            id: badge
            required property string modelData
            objectName: "lockBadge_" + modelData
            implicitWidth: button.implicitWidth + Kirigami.Units.smallSpacing * 2
            implicitHeight: button.implicitHeight + Kirigami.Units.smallSpacing * 2
            onImplicitWidthChanged: locks.measure()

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
