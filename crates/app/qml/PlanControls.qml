import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The plan's controls (D-48): the scale bar at the bottom left, and at the bottom right zoom
// out, the zoom in per cent (a click fits the plan), zoom in, the grid, the walls' lengths
// ("Maße") and snapping. They lie
// over the plan and leave its pointer events alone. Zoom goes through `zoomRequested`, the
// window's own zoom (PlanArea.zoomBy), so keys and buttons do the same.
//
//   ┌─────────────────────────────────────────┐
//   │                                         │
//   │ ├── 1 m ──┤   [-] 87 % [+] Raster 25 cm Maße Einrasten │
//   └─────────────────────────────────────────┘
Item {
    id: controls

    required property var texts
    required property var controller
    /// The scale bar and the cluster show (the plan is on view, not the 3D view); the lock badges
    /// always do.
    property bool shown: true
    /// The plan's free area (between the grips and open columns): the lock badges stand in it.
    property real freeLeft: 0
    property real freeWidth: width
    /// Pixels per metre of the plan on screen.
    property real zoom: 1
    /// The grid is drawn (set by the window, which keeps it).
    property bool gridShown: true
    /// Wall lengths are shown outside the build mode (set by the window, which keeps it), and
    /// the build mode shows them always: then the switch is on and cannot be turned off.
    property bool lengthsShown: false
    property bool lengthsLocked: false
    /// What 100 % is, in pixels per metre.
    readonly property real basePxPerM: KanteStyle.unit(40)
    readonly property real margin: Kirigami.Units.largeSpacing
    /// The height the controls take at the bottom, margins included.
    readonly property real band: Math.max(scale.implicitHeight, cluster.implicitHeight) + 2 * margin
    readonly property var _grids: controller.choicesJson ? (JSON.parse(controller.choicesJson).grid || []) : []

    signal zoomRequested(string how)
    /// A lock badge asks for the layers' list.
    signal lockClicked()
    signal gridToggled(bool shown)
    signal lengthsToggled(bool shown)

    // Locked layers at the top edge (D-50): a click opens the layers' list.
    PlanLocks {
        objectName: "planLocks"
        x: controls.freeLeft + (controls.freeWidth - width) / 2
        y: Kirigami.Units.largeSpacing
        maxWidth: controls.freeWidth - 2 * Kirigami.Units.largeSpacing
        texts: controls.texts
        controller: controls.controller
        onClicked: controls.lockClicked()
    }

    KanteScaleBar {
        id: scale
        objectName: "scaleBar"
        visible: controls.shown && length > 0
        anchors.left: parent.left
        anchors.bottom: parent.bottom
        anchors.margins: controls.margin
        pixelsPerUnit: controls.zoom
    }

    KanteCard {
        id: cluster
        objectName: "zoomCluster"
        visible: controls.shown
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        anchors.margins: controls.margin
        implicitWidth: row.implicitWidth + Kirigami.Units.smallSpacing * 2
        implicitHeight: row.implicitHeight + Kirigami.Units.smallSpacing * 2

        RowLayout {
            id: row
            anchors.centerIn: parent
            spacing: Kirigami.Units.smallSpacing

            KanteToolButton {
                objectName: "zoomOutButton"
                display: QQC2.AbstractButton.IconOnly
                icon.name: "zoom-out"
                text: controls.texts.t("menu.zoomOut")
                Accessible.name: text
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: controls.zoomRequested("out")
            }
            KanteToolButton {
                objectName: "zoomValue"
                text: controls.texts.t("plan.zoomValue", { percent: Math.round(100 * controls.zoom / controls.basePxPerM) })
                Accessible.name: text
                Accessible.description: controls.texts.t("menu.zoomFit")
                QQC2.ToolTip.text: controls.texts.t("menu.zoomFit")
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: controls.zoomRequested("fit")
            }
            KanteToolButton {
                objectName: "zoomInButton"
                display: QQC2.AbstractButton.IconOnly
                icon.name: "zoom-in"
                text: controls.texts.t("menu.zoomIn")
                Accessible.name: text
                QQC2.ToolTip.text: text
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onClicked: controls.zoomRequested("in")
            }

            KanteToolButton {
                objectName: "gridToggle"
                text: controls.texts.t("plan.gridToggle")
                icon.name: "view-grid"
                checkable: true
                checked: controls.gridShown
                fillChecked: false
                Accessible.name: text
                QQC2.ToolTip.text: controls.texts.t("plan.gridToggleTip")
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onToggled: controls.gridToggled(checked)
            }
            // The grid's spacing, which is also what snapping rounds to.
            KanteComboBox {
                objectName: "gridBox"
                Accessible.name: controls.texts.t("tool.grid")
                textRole: "text"
                valueRole: "value"
                model: controls._grids.map(g => ({ value: g.id, text: controls.texts.t("grid." + g.id) }))
                currentIndex: controls._grids.findIndex(g => g.id === controls.controller.gridName)
                onActivated: controls.controller.setGrid(String(currentValue))
                QQC2.ToolTip.text: controls.texts.t("tool.gridTip")
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            }
            KanteToolButton {
                objectName: "lengthsToggle"
                text: controls.texts.t("plan.lengthsToggle")
                icon.name: "measure"
                checkable: true
                checked: controls.lengthsLocked || controls.lengthsShown
                enabled: !controls.lengthsLocked
                fillChecked: false
                Accessible.name: text
                QQC2.ToolTip.text: controls.texts.t("plan.lengthsToggleTip")
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                onToggled: controls.lengthsToggled(checked)
            }
            KanteToolButton {
                objectName: "snapButton"
                text: controls.texts.t("tool.snapping")
                checkable: true
                checked: controls.controller.snappingOn
                onToggled: controls.controller.setSnapping(checked)
                QQC2.ToolTip.text: controls.texts.t("tool.snappingTip")
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
            }
        }
    }
}
