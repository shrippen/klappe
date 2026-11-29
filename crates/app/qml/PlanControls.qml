import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData

// The plan's controls (D-48): the scale bar at the bottom left, and at the bottom right zoom
// out, the zoom in per cent (a click fits the plan), zoom in, the grid, the walls' lengths
// ("Maße") and snapping. They lie over the plan, in the free area between the open columns
// (PlanArea.freeArea, Q3-02), and leave its pointer events alone. Where that is too narrow
// for both, the cluster wraps to rows and the scale bar stands above it. Zoom goes through `zoomRequested`, the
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
    /// The scale bar and the cluster show (the plan is on view, not the 3D view).
    property bool shown: true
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
    /// The scale bar does not fit beside the cluster and stands above it.
    readonly property bool stacked: scale.implicitWidth + cluster.implicitWidth + 3 * margin > width
    /// The height the controls take at the bottom, margins included.
    readonly property real band: (stacked ? scale.implicitHeight + cluster.implicitHeight + margin
                                          : Math.max(scale.implicitHeight, cluster.implicitHeight)) + 2 * margin
    readonly property var _grids: ChoiceData.of(controller.choicesJson).grid

    signal zoomRequested(string how)
    signal gridToggled(bool shown)
    signal lengthsToggled(bool shown)

    KanteScaleBar {
        id: scale
        objectName: "scaleBar"
        visible: controls.shown && length > 0
        anchors.left: parent.left
        anchors.bottom: controls.stacked ? cluster.top : parent.bottom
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
        // The width the cluster takes in one row; the Flow's own implicit width follows its width.
        readonly property real oneRow: {
            let w = 0
            for (const item of row.children) {
                w += item.visible ? item.implicitWidth + row.spacing : 0
            }
            return Math.max(0, w - row.spacing)
        }
        implicitWidth: Math.min(oneRow, controls.width - 2 * controls.margin - 2 * Kirigami.Units.smallSpacing)
                       + Kirigami.Units.smallSpacing * 2
        implicitHeight: row.implicitHeight + Kirigami.Units.smallSpacing * 2

        Flow {
            id: row
            anchors.centerIn: parent
            width: cluster.implicitWidth - 2 * Kirigami.Units.smallSpacing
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
