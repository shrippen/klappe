import QtQuick

// The keys of the plan: Escape (one step per press), the keys of the selection and of a way.
// Moved out of PlanArea, which keeps what they read.
Item {
    id: keys

    required property var area
    /// The 3D view (FreeView); a drag in it keeps Escape for itself.
    required property var freeView
    /// The plan's canvas (KanteShapeCanvas).
    required property var canvas

    // The one Escape of the plan (LH-101, Q1-04): the first step that applies ends, so a dialog
    // keeps Escape while none does. The order:
    //   drag > armed click (LH-104, LH-105, LH-109) > scale > measure > area > selection > tool.
    // Returns what to run, or null.
    function escapeStep() {
        if (area.dragging) {
            return () => {
                area.dragAborted = true
                area.dragging = false
                area.controller.cancelDrag()
            }
        }
        if (area.controller.armed) {
            return area.fieldTyping ? null : () => area.controller.cancelArm()
        }
        if (area.tool === "scale" && area.controller.scalePoints > 0) {
            return () => area.controller.cancelScale()
        }
        if (area.tool === "measure" && area.controller.measuring) {
            return () => area.controller.cancelMeasure()
        }
        if (area.drawsArea) {
            return () => area.controller.cancelArea()
        }
        if (area.textFocused || keys.freeView.dragging) {
            return null
        }
        if (area.hasSelection && area.tool === "select") {
            return () => area.controller.clearSelection()
        }
        if (area.controller.loaded && area.tool !== "select") {
            return () => area.selectToolRequested()
        }
        return null
    }
    Shortcut {
        sequence: "Escape"
        enabled: keys.escapeStep() !== null
        onActivated: keys.escapeStep()()
    }

    Shortcut {
        sequence: "Delete"
        enabled: area.hasSelection
        onActivated: area.controller.removeSelected()
    }
    Shortcut {
        sequence: "Ctrl+D"
        enabled: area.hasSelection
        onActivated: area.controller.duplicateSelected()
    }
    Shortcut {
        sequence: "F2"
        enabled: area.hasSelection && area.controller.selectedKey.indexOf("note:") === 0
        onActivated: area.controller.editSelectedNote()
    }
    Shortcut {
        sequence: "G"
        enabled: area.hasSelection
        onActivated: area.controller.straightenSelected()
    }
    Shortcut {
        sequence: "R"
        enabled: area.hasSelection
        onActivated: area.controller.turnSelected(area.turnStepDeg)
    }
    Shortcut {
        sequence: "Shift+R"
        enabled: area.hasSelection
        onActivated: area.controller.turnSelected(-area.turnStepDeg)
    }

    // The arrow keys move the selected way by a grid step (LH-107). Only with a grip of a way
    // selected: else they pan the plan (Kante).
    readonly property bool wayKeys: area.hasSelection && keys.canvas.activeFocus && !area.dragging
        && /^(figure|camera)via:/.test(area.controller.selectedKey)
    Shortcut {
        sequence: "Left"
        enabled: keys.wayKeys
        onActivated: area.controller.nudgeWay(-1, 0)
    }
    Shortcut {
        sequence: "Right"
        enabled: keys.wayKeys
        onActivated: area.controller.nudgeWay(1, 0)
    }
    Shortcut {
        sequence: "Up"
        enabled: keys.wayKeys
        onActivated: area.controller.nudgeWay(0, -1)
    }
    Shortcut {
        sequence: "Down"
        enabled: keys.wayKeys
        onActivated: area.controller.nudgeWay(0, 1)
    }
}
