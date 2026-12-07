import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "SyncData.js" as SyncData

// The files both sides changed (D-73): one row each with how it clashed and the choice, mine
// or the server's; Apply hands the choices on, Later leaves everything as it is. The version
// not kept stays beside the other as a conflict copy.
//
//   Konflikte beim Abgleich
//   szene-12.fountain   hier und auf dem Server geändert    [ Meine | Vom Server ]
//   Plan A.yaml         hier gelöscht, auf dem Server …     [ Meine | Vom Server ]
//   Die andere Fassung bleibt daneben als „<Name>.konflikt-<Datum>“ auf diesem Rechner.
//                                                          [ Später ] [ Übernehmen ]
Item {
    id: ask

    required property var texts
    required property var controller
    readonly property alias dialog: dialog

    /// The conflicts, as the controller has them: `[{ path, kind, choose }]`.
    readonly property var rows: SyncData.list(controller.syncConflicts)
    /// What was picked: path -> 0 (mine) or 1 (the server's); mine for the rest.
    property var picks: ({})
    /// The list is as high as this many grid units at most.
    readonly property real listUnits: 20

    // The choices of the rows that have one, as `syncResolve` takes them.
    function choices() {
        return rows.filter(r => r.choose).map(r => ({ path: r.path, keep: picks[r.path] === 1 ? "theirs" : "mine" }))
    }

    function open() {
        picks = {}
        dialog.open()
    }

    KanteDialog {
        id: dialog
        objectName: "conflictDialog"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Large
        title: ask.texts.t("sync.conflictTitle")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: ask.texts.t("sync.apply")
        rejectText: ask.texts.t("sync.later")
        // A run changes what the choices rest on; they wait for it.
        acceptEnabled: ask.controller.syncState !== "busy"
        onAccepted: {
            const choices = ask.choices()
            if (choices.length > 0) {
                ask.controller.syncResolve(JSON.stringify(choices))
            }
        }

        ColumnLayout {
            width: parent ? parent.width : implicitWidth
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: ask.texts.t("sync.conflictAsk")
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
                        model: ask.rows

                        delegate: RowLayout {
                            id: line
                            required property var modelData
                            Layout.fillWidth: true
                            spacing: Kirigami.Units.largeSpacing

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 0

                                QQC2.Label {
                                    objectName: "conflictPath"
                                    Layout.fillWidth: true
                                    elide: Text.ElideMiddle
                                    font.bold: true
                                    text: line.modelData.path
                                }
                                QQC2.Label {
                                    objectName: "conflictKind"
                                    Layout.fillWidth: true
                                    wrapMode: Text.Wrap
                                    color: KanteStyle.mutedTextColor
                                    text: ask.texts.t("sync.kind." + line.modelData.kind)
                                        + (line.modelData.choose ? "" : ". " + ask.texts.t("sync.caseHint"))
                                }
                            }
                            KanteSegmented {
                                objectName: "conflictChoice"
                                visible: line.modelData.choose
                                Accessible.name: line.modelData.path
                                model: [ask.texts.t("sync.mine"), ask.texts.t("sync.theirs")]
                                currentIndex: ask.picks[line.modelData.path] === 1 ? 1 : 0
                                onActivated: index => {
                                    currentIndex = index
                                    const next = Object.assign({}, ask.picks)
                                    next[line.modelData.path] = index
                                    ask.picks = next
                                }
                            }
                        }
                    }
                }
            }

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: ask.texts.t("sync.conflictCopy")
            }
        }
    }
}
