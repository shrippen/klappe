import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante
import "AbzugData.js" as Data

// D-70 F1: the one page of the Abzug window.
//
//  ┌ Karte      [Karte ▾] [Ordner wählen …]  name, files, size ┐
//  │ Ziele      /ssd1  1,2 TB frei  [Entfernen]  …  [+ Ziel]    │
//  │ Vorlage    [{datum}/{karte}/{pfad}]  Beispiel: 2026-12-06/A001/…
//  │ Projekt    path [Projektordner wählen …]                    │
//  │ [Abziehen]  (why not, when it cannot start)                 │
//  │ Fortschritt (running) or Ergebnis (finished)                │
//  └─────────────────────────────────────────────────────────────┘
//
// Everything comes from `controller`; the inputs are locked while a run goes on. Starting is
// never automatic. `askStop` shows the question of the closing window.
Item {
    id: page

    required property var controller
    required property var texts
    property bool askStop: false
    signal quitNow()

    readonly property string phase: controller.state
    readonly property bool locked: phase !== "idle"

    // Each JSON text of the controller is read here, once.
    readonly property var card: Data.of(controller.cardJson)
    readonly property var found: Data.of(controller.cardsJson)
    readonly property var targets: Data.of(controller.targetsJson)
    readonly property var preview: Data.of(controller.previewJson)
    readonly property var project: Data.of(controller.projectJson)
    readonly property var step: Data.of(controller.progressJson)
    readonly property var outcome: Data.of(controller.outcomeJson)
    readonly property var notice: Data.of(controller.settingsNotice)

    // The question belongs to the run it was asked in.
    onPhaseChanged: {
        if (phase !== "running") {
            askStop = false
        }
    }

    implicitWidth: KanteStyle.unit(640)
    implicitHeight: KanteStyle.unit(720)

    KanteScrollArea {
        anchors.fill: parent

        ColumnLayout {
            width: parent.width
            spacing: KanteStyle.unit(20)

            KanteCallout {
                objectName: "settingsNotice"
                Layout.fillWidth: true
                Layout.margins: KanteStyle.unit(16)
                Layout.bottomMargin: 0
                visible: page.notice !== null
                kind: KanteCallout.Kind.Warn
                text: page.notice === null ? ""
                    : page.texts.t("settings." + page.notice.kind, {path: page.notice.path})
            }

            StopAsk {
                objectName: "stopAsk"
                Layout.fillWidth: true
                Layout.margins: KanteStyle.unit(16)
                Layout.bottomMargin: 0
                visible: page.askStop && page.phase === "running"
                texts: page.texts
                onStop: page.quitNow()
                onKeep: page.askStop = false
            }

            ColumnLayout {
                Layout.fillWidth: true
                Layout.topMargin: KanteStyle.unit(16)
                Layout.leftMargin: KanteStyle.unit(16)
                Layout.rightMargin: KanteStyle.unit(16)
                Layout.bottomMargin: KanteStyle.unit(16)
                spacing: KanteStyle.unit(20)

                CardSection {
                    Layout.fillWidth: true
                    card: page.card
                    found: page.found
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                    onPickFolder: cardFolder.open()
                }
                TargetSection {
                    Layout.fillWidth: true
                    targets: page.targets
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                    onPickFolder: targetFolder.open()
                }
                TemplateSection {
                    Layout.fillWidth: true
                    preview: page.preview
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                }
                ProjectSection {
                    Layout.fillWidth: true
                    project: page.project
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                    onPickFolder: projectFolder.open()
                }

                RowLayout {
                    Layout.fillWidth: true
                    visible: page.phase === "idle"
                    spacing: KanteStyle.unit(12)

                    KanteButton {
                        objectName: "start"
                        text: page.texts.t("start")
                        emphasis: KanteButton.Emphasis.Primary
                        size: KanteButton.Size.Large
                        enabled: page.controller.gap === ""
                        onClicked: page.controller.start()
                    }
                    QQC2.Label {
                        objectName: "gap"
                        Layout.fillWidth: true
                        visible: page.controller.gap !== ""
                        text: page.texts.t(page.controller.gap)
                        wrapMode: Text.WordWrap
                        color: KanteStyle.mutedTextColor
                    }
                }

                RunSection {
                    objectName: "run"
                    Layout.fillWidth: true
                    visible: page.phase === "running"
                    step: page.step
                    targets: page.targets
                    controller: page.controller
                    texts: page.texts
                }
                ResultSection {
                    objectName: "result"
                    Layout.fillWidth: true
                    visible: page.phase === "finished"
                    outcome: page.outcome
                    controller: page.controller
                    texts: page.texts
                    onAgain: page.controller.again()
                }
            }
        }
    }

    FolderPick {
        id: cardFolder
        onChosen: url => page.controller.chooseCard(url)
    }
    FolderPick {
        id: targetFolder
        onChosen: url => page.controller.addTarget(url)
    }
    FolderPick {
        id: projectFolder
        onChosen: url => page.controller.setProject(url)
    }
}
