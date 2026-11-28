import QtQuick
import QtQuick.Layouts
import "../../qml"

// The window below the header, as Main builds it: tool bar, then the work area (the Workspace tests).
ColumnLayout {
    id: window

    required property var texts
    required property var controller
    property var shot: null
    property alias bar: bar
    property alias workspace: work
    // What stands left of the work area, as the module bar does (D-11).
    property real lead: 0
    spacing: 0

    PlanTools {
        id: bar
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        Layout.leftMargin: window.lead
        compact: work.tier !== Workspace.Tier.Wide || work.width < work.wideMin
        words: work.tier === Workspace.Tier.Wide
        texts: window.texts
        controller: window.controller
    }
    Workspace {
        id: work
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.leftMargin: window.lead
        tierWidth: width + window.lead
        texts: window.texts
        controller: window.controller
        shot: window.shot
    }
}
