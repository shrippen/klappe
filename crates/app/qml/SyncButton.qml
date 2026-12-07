import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "SyncData.js" as SyncData

// The header's button for the sync (D-73): shows how the project stands with its server folder
// and syncs on a click; with conflicts or a plan kept back it asks for the dialog instead.
// Only a project linked to a server folder has one.
//
//   [ ⟳ Abgeglichen ]   [ ⟳ Gleicht ab … ]   [ ! Konflikte: 2 ]   [ ⊘ Offline ]   [ ✕ Fehler ]
KanteButton {
    id: button

    required property var texts
    required property var controller

    /// The user wants to settle the conflicts.
    signal conflictsRequested()
    /// The user wants to see the plan a run kept back.
    signal heldRequested()

    readonly property string mode: controller.syncState
    readonly property int conflictCount: SyncData.list(controller.syncConflicts).length
    readonly property string last: controller.syncLast > 0
        ? new Date(controller.syncLast).toLocaleTimeString(Qt.locale(), Locale.ShortFormat)
        : texts.t("sync.never")

    objectName: "syncButton"
    visible: controller.loaded && mode !== ""
    emphasis: KanteButton.Emphasis.Quiet
    size: KanteButton.Size.Small
    busy: mode === "busy"
    text: texts.t("sync.button." + mode, { n: conflictCount })
    icon.name: ({ ok: "emblem-ok-symbolic", conflicts: "dialog-warning", held: "dialog-warning",
                  offline: "network-offline", error: "dialog-error" })[mode] || ""
    Accessible.description: tipText

    readonly property string tipText: texts.t("sync.tip", { time: last })

    onClicked: {
        if (mode === "conflicts") {
            conflictsRequested()
        } else if (mode === "held") {
            heldRequested()
        } else if (mode !== "busy") {
            controller.syncNow()
        }
    }

    QQC2.ToolTip.text: tipText
    QQC2.ToolTip.visible: hovered
    QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
}
