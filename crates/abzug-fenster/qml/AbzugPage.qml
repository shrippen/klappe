import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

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

    implicitWidth: KanteStyle.unit(640)
    implicitHeight: KanteStyle.unit(720)

    KanteScrollArea {
        anchors.fill: parent

        ColumnLayout {
            width: parent.width
            spacing: KanteStyle.unit(20)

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
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                    onPickFolder: cardFolder.open()
                }
                TargetSection {
                    Layout.fillWidth: true
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                    onPickFolder: targetFolder.open()
                }
                TemplateSection {
                    Layout.fillWidth: true
                    controller: page.controller
                    texts: page.texts
                    locked: page.locked
                }
                ProjectSection {
                    Layout.fillWidth: true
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
                    controller: page.controller
                    texts: page.texts
                }
                ResultSection {
                    objectName: "result"
                    Layout.fillWidth: true
                    visible: page.phase === "finished"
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
