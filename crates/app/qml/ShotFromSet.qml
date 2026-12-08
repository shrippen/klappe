import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "SetData.js" as SetData

// What the set recorded for the selected shot (LF-73, E-20): takes, shooting days, the last take,
// HDRI and splats; and for every checklist point the set says is done a button that takes it
// over. Nothing shows while the set recorded nothing for the shot.
//
//  VOM SET
//  Takes 3 · Drehtage 2 · Letzter Take 12/4 T3, 2026-12-08 14:20
//  HDRI mitgenommen · Splats S1, S2
//  Clean Plate                          [ Erledigt übernehmen ]
ColumnLayout {
    id: block

    required property var texts
    required property var controller
    /// The shot row (`shotsJson`); null for none.
    property var shot: null

    readonly property var view: SetData.view(controller.fromSetJson)
    readonly property string shotId: shot ? shot.id : ""
    readonly property var info: SetData.shotOf(view, shotId)
    readonly property var suggestions: SetData.suggestionsOf(view, shotId)

    visible: info !== null || suggestions.length > 0
    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: block.texts.t("fromSet.title") }

    QQC2.Label {
        objectName: "fromSetCounts"
        Layout.fillWidth: true
        visible: block.info !== null
        wrapMode: Text.Wrap
        text: block.info ? block.texts.t("fromSet.counts", {
            takes: block.info.takes,
            days: block.info.days
        }) : ""
    }
    QQC2.Label {
        objectName: "fromSetLast"
        Layout.fillWidth: true
        visible: block.info !== null && block.info.last_slate !== ""
        wrapMode: Text.Wrap
        text: block.info ? block.texts.t("fromSet.last", {
            slate: block.info.last_slate,
            time: block.info.last_time
        }) : ""
    }
    QQC2.Label {
        objectName: "fromSetHdri"
        Layout.fillWidth: true
        visible: block.info !== null && block.info.hdri
        text: block.texts.t("fromSet.hdri")
    }
    QQC2.Label {
        objectName: "fromSetSplats"
        Layout.fillWidth: true
        visible: block.info !== null && block.info.splats.length > 0
        wrapMode: Text.Wrap
        text: block.info ? block.texts.t("fromSet.splats", { names: block.info.splats.join(", ") }) : ""
    }

    Repeater {
        model: block.suggestions
        delegate: RowLayout {
            id: row

            required property var modelData

            objectName: "fromSetDone_" + modelData.point
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            QQC2.Label {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                wrapMode: Text.Wrap
                text: row.modelData.name
            }
            KanteButton {
                objectName: "fromSetTake"
                text: block.texts.t("fromSet.take")
                Accessible.name: block.texts.t("fromSet.take") + ": " + row.modelData.name
                onClicked: block.controller.takeSetDone(block.shotId, row.modelData.point)
            }
        }
    }
}
