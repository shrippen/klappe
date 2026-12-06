import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "MaterialData.js" as MaterialData

// D-68: the right column of the material module, the recording chosen. Its files with part,
// camera, frame rate, length and colour profile (a missing file can be forgotten), its role, where
// it belongs (scene, shot, take), the recording it witnesses and what Klappe suggests, each with
// its reason, to accept or reject. Changes go to the controller at once; the data comes back.
//
//  ┌ C0001.NEV ─────────────────────┐
//  │ DATEIEN                        │
//  │ C0001.NEV  Original            │
//  │ Kamera: Nikon Z 9 · 25 B/s …   │
//  │ ROLLE      [Hauptshot ▾]       │
//  │ ZUORDNUNG  [12 …▾] [12.3▾] [1] │
//  │ VORSCHLÄGE                     │
//  │ Klappe: Szene 12, Shot 3 …     │
//  │ [Annehmen] [Ablehnen]          │
//  └────────────────────────────────┘
ColumnLayout {
    id: pane

    required property var texts
    required property var controller
    /// The recording shown; null for none.
    property var recording: null
    /// The material data (`MaterialData.of`).
    property var material: MaterialData.of("")
    /// A source is being read: nothing here changes meanwhile.
    property bool busy: false

    readonly property string source: material.current

    spacing: Kirigami.Units.smallSpacing
    enabled: !busy

    // The boxes' entries: "none" first, then the choices. Functions of the data, so `sync` reads
    // them as they are now, not as a binding last made them.
    function roleChoices() {
        return [{ id: "", label: texts.t("material.noRole") }].concat(material.roles)
    }
    function sceneChoices() {
        return [{ id: "", label: texts.t("material.noScene") }].concat(material.scenes)
    }
    function shotChoices() {
        const scene = recording ? MaterialData.sceneOf(material, recording.scene) : null
        return [{ id: "", label: texts.t("material.noShot") }].concat(scene ? scene.shots : [])
    }

    function indexOf(choices, id) {
        const at = choices.findIndex(c => c.id === (id || ""))
        return at < 0 ? 0 : at
    }

    // The boxes show what the data says, also after a change was refused. Called late, after
    // the boxes took their new entries (a new model resets the box).
    function sync() {
        roleBox.currentIndex = indexOf(roleChoices(), recording ? recording.role : "")
        sceneBox.currentIndex = indexOf(sceneChoices(), recording ? recording.scene : "")
        shotBox.currentIndex = indexOf(shotChoices(), recording ? recording.shot : "")
        takeField.text = recording && recording.take !== null ? String(recording.take) : ""
    }

    function assign(sceneId, shotId) {
        controller.materialAssign(source, recording.id, sceneId, shotId, takeField.text)
        Qt.callLater(sync)
    }

    onRecordingChanged: Qt.callLater(sync)
    onMaterialChanged: Qt.callLater(sync)
    Component.onCompleted: sync()

    QQC2.Label {
        objectName: "recordingName"
        Layout.fillWidth: true
        elide: Text.ElideRight
        font.bold: true
        text: pane.recording ? pane.recording.name : ""
    }

    KanteSectionLabel { text: pane.texts.t("material.files"); rule: true; Layout.fillWidth: true }

    Repeater {
        model: pane.recording ? pane.recording.files : []

        ColumnLayout {
            id: file
            required property var modelData
            objectName: "file." + modelData.path
            Layout.fillWidth: true
            spacing: 0

            RowLayout {
                Layout.fillWidth: true
                QQC2.Label {
                    Layout.fillWidth: true
                    elide: Text.ElideMiddle
                    text: file.modelData.name
                }
                QQC2.Label {
                    color: KanteStyle.mutedTextColor
                    text: file.modelData.part
                }
                QQC2.Label {
                    visible: file.modelData.missing
                    color: KanteStyle.warningColor
                    font.bold: true
                    text: "! " + pane.texts.t("material.fileMissing")
                }
                KanteButton {
                    objectName: "forget." + file.modelData.path
                    visible: file.modelData.missing
                    text: pane.texts.t("material.forget")
                    onClicked: pane.controller.materialForget(pane.source, file.modelData.path)
                }
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                visible: text !== ""
                text: [
                    [pane.texts.t("material.file.camera"), file.modelData.camera],
                    [pane.texts.t("material.file.frameRate"), file.modelData.frameRate],
                    [pane.texts.t("material.file.length"), file.modelData.length],
                    [pane.texts.t("material.file.profile"), file.modelData.colourProfile]
                ].filter(pair => pair[1] !== "").map(pair => pair[0] + ": " + pair[1]).join(" · ")
            }
        }
    }

    KanteSectionLabel { text: pane.texts.t("material.role"); rule: true; Layout.fillWidth: true }
    KanteComboBox {
        id: roleBox
        objectName: "roleBox"
        Layout.fillWidth: true
        Accessible.name: pane.texts.t("material.role")
        model: pane.roleChoices().map(c => c.label)
        onActivated: index => {
            pane.controller.materialRole(pane.source, pane.recording.id, pane.roleChoices()[index].id)
            Qt.callLater(pane.sync)
        }
    }

    KanteSectionLabel { text: pane.texts.t("material.assignment"); rule: true; Layout.fillWidth: true }
    KanteComboBox {
        id: sceneBox
        objectName: "sceneBox"
        Layout.fillWidth: true
        Accessible.name: pane.texts.t("material.scene")
        model: pane.sceneChoices().map(c => c.label)
        // A new scene drops the shot: it belongs to the old one.
        onActivated: index => pane.assign(pane.sceneChoices()[index].id, "")
    }
    KanteComboBox {
        id: shotBox
        objectName: "shotBox"
        Layout.fillWidth: true
        enabled: pane.recording !== null && pane.recording.scene !== null
        Accessible.name: pane.texts.t("material.shot")
        model: pane.shotChoices().map(c => c.label)
        onActivated: index => pane.assign(pane.recording.scene || "", pane.shotChoices()[index].id)
    }
    RowLayout {
        Layout.fillWidth: true
        QQC2.Label { text: pane.texts.t("material.take") }
        KanteTextField {
            id: takeField
            objectName: "takeField"
            Layout.fillWidth: true
            inputMethodHints: Qt.ImhDigitsOnly
            Accessible.name: pane.texts.t("material.take")
            onEditingFinished: pane.assign(pane.recording.scene || "", pane.recording.shot || "")
        }
    }

    QQC2.Label {
        objectName: "witnessOf"
        visible: pane.recording !== null && pane.recording.witnessOf !== null
        Layout.fillWidth: true
        elide: Text.ElideRight
        text: pane.recording ? pane.texts.t("material.witnessOf") + ": " + pane.recording.witness : ""
    }

    KanteSectionLabel {
        visible: pane.recording !== null && pane.recording.suggestions.length > 0
        text: pane.texts.t("material.suggestions")
        rule: true
        Layout.fillWidth: true
    }

    Repeater {
        model: pane.recording ? pane.recording.suggestions : []

        ColumnLayout {
            id: suggestion
            required property var modelData
            objectName: "suggestion." + modelData.key
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: suggestion.modelData.text
            }
            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: suggestion.modelData.reason
            }
            RowLayout {
                KanteButton {
                    objectName: "accept." + suggestion.modelData.key
                    text: pane.texts.t("material.accept")
                    onClicked: pane.controller.materialAccept(pane.source, pane.recording.id, suggestion.modelData.key)
                }
                KanteButton {
                    objectName: "reject." + suggestion.modelData.key
                    text: pane.texts.t("material.reject")
                    onClicked: pane.controller.materialReject(pane.source, pane.recording.id, suggestion.modelData.key)
                }
            }
        }
    }

    Item { Layout.fillHeight: true }
}
