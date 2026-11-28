import QtQuick
import org.kde.kirigami as Kirigami
import Kante

// What stands over the plan when the plan is not all there is (D-17, D-21):
//  - the scene is shot nowhere yet: an empty state with a choice of location,
//  - it is shot, but has no plan: the empty state with a button for one,
//  - the plan on view is drawn on another set than the scene is shot at: a notice above it,
//    under the badges of the locked layers.
Item {
    id: notices

    required property var texts
    required property var controller
    /// The overview (`projectJson`), parsed; null without a project.
    required property var project
    /// The scene without a plan: { number } or null.
    required property var planless
    /// The project dialog is to make a location (see PlanNotShot).
    signal newLocationRequested(string name, string place)
    /// A lock badge asks for the layers' list.
    signal lockClicked()

    /// What the open columns and grips take at the right edge of the plan (this item is the free
    /// area left of it), in px: the layers button reaches into the free area by the rest.
    property real rightInset: 0
    // What the layers button at the top right takes.
    readonly property real layersRoom: Kirigami.Units.gridUnit * 8
    readonly property var notShot: project ? project.not_shot || null : null
    readonly property var elsewhere: project ? project.elsewhere || null : null
    readonly property var planName: {
        const plan = project ? project.plans.find(p => p.id === project.plan) : null
        return plan ? plan.name : ""
    }

    Loader {
        active: notices.notShot !== null
        anchors.centerIn: parent
        width: Math.min(notices.width, Kirigami.Units.gridUnit * 24)
        sourceComponent: PlanNotShot {
            texts: notices.texts
            controller: notices.controller
            locations: notices.project.locations
            place: notices.project.places.find(p => p.id === notices.notShot.place) || null
            notShot: notices.notShot
            onNewLocationRequested: (name, place) => notices.newLocationRequested(name, place)
        }
    }
    Loader {
        active: notices.notShot === null && notices.planless !== null
        anchors.centerIn: parent
        width: Math.min(notices.width, Kirigami.Units.gridUnit * 24)
        sourceComponent: PlanNone {
            texts: notices.texts
            controller: notices.controller
            scene: notices.planless
        }
    }
    // The top stack: the lock badges (D-50) above the notice that the plan is drawn on another set
    // (D-21), at the left of the free area and not over the layers button at the right edge.
    Column {
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.margins: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.smallSpacing
        width: Math.min(notices.width - 2 * Kirigami.Units.largeSpacing - Math.max(0, notices.layersRoom - notices.rightInset),
            Kirigami.Units.gridUnit * 34)

        PlanLocks {
            texts: notices.texts
            controller: notices.controller
            maxWidth: parent.width
            onClicked: notices.lockClicked()
        }
        Loader {
            active: notices.elsewhere !== null
            width: parent.width
            sourceComponent: PlanElsewhere {
                texts: notices.texts
                controller: notices.controller
                plan: notices.planName
                elsewhere: notices.elsewhere
            }
        }
    }
}
