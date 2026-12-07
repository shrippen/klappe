import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "SyncData.js" as SyncData

// A run that would delete too much did nothing (D-73): the reason in a sentence, the files the
// plan touches, and the choice to carry it out or to leave it.
//
//   Abgleich angehalten
//   Hier fehlt mehr als die Hälfte der Dateien vom letzten Abgleich. Der Abgleich würde sie
//   auch auf dem Server löschen.
//   szene-12.fountain   auf dem Server löschen
//                                                     [ Nichts tun ] [ Löschen ]
Item {
    id: ask

    required property var texts
    required property var controller
    readonly property alias dialog: dialog

    /// `{ reason, side, steps: [{ path, action }] }`; empty without a kept plan.
    readonly property var held: SyncData.object(controller.syncHeld) || { reason: "", side: "", steps: [] }

    /// The list is as high as this many grid units at most.
    readonly property real listUnits: 20

    function open() {
        dialog.open()
    }

    KanteDialog {
        id: dialog
        objectName: "heldDialog"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Medium
        destructive: true
        title: ask.texts.t("sync.heldTitle")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: ask.texts.t("sync.heldDelete")
        rejectText: ask.texts.t("sync.heldNothing")
        acceptEnabled: ask.controller.syncState !== "busy"
        onAccepted: ask.controller.syncConfirm()
        onRejected: ask.controller.syncDiscard()

        ColumnLayout {
            width: parent ? parent.width : implicitWidth
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "heldReason"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: ask.texts.t("sync.held." + ask.held.reason + "." + ask.held.side)
            }
            // A long list scrolls; the buttons stay.
            QQC2.ScrollView {
                id: scroll
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(list.implicitHeight, Kirigami.Units.gridUnit * ask.listUnits)
                contentWidth: availableWidth

                ColumnLayout {
                    id: list
                    width: scroll.availableWidth
                    spacing: Kirigami.Units.smallSpacing

                    Repeater {
                        model: ask.held.steps

                        delegate: RowLayout {
                            id: step
                            required property var modelData
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.largeSpacing

                            QQC2.Label {
                                objectName: "heldPath"
                                Layout.fillWidth: true
                                elide: Text.ElideMiddle
                                text: step.modelData.path
                            }
                            QQC2.Label {
                                objectName: "heldAction"
                                color: KanteStyle.mutedTextColor
                                text: ask.texts.t("sync.action." + step.modelData.action)
                            }
                        }
                    }
                }
            }
        }
    }
}
