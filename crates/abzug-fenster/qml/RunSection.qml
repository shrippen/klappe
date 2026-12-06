import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1: the progress below the inputs. The run copies every file to all targets in one pass and
// then reads the copies back, so each target's bar is the copy as its first half and the
// check as its second.
ColumnLayout {
    id: section

    required property var controller
    required property var texts

    readonly property var step: section.controller.progressJson === ""
        ? null : JSON.parse(section.controller.progressJson)
    readonly property var targets: JSON.parse(controller.targetsJson)
    readonly property bool copying: step !== null && step.phase === "copy"
    readonly property real fraction: {
        if (step === null) {
            return 0
        }
        if (copying) {
            return step.bytes_total > 0 ? step.bytes_done / step.bytes_total / 2 : 0
        }
        return 0.5 + step.file / Math.max(step.files, 1) / 2
    }

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: section.texts.t("run.title")
        rule: true
    }

    QQC2.Label {
        objectName: "runLine"
        Layout.fillWidth: true
        elide: Text.ElideMiddle
        text: section.step === null ? "" : section.texts.t(section.copying ? "run.copy" : "run.verify",
            {file: section.step.file, files: section.step.files, name: section.step.name})
    }

    RowLayout {
        Layout.fillWidth: true
        visible: section.copying
        spacing: KanteStyle.unit(16)

        QQC2.Label {
            objectName: "runBytes"
            text: section.copying ? section.texts.t("run.bytes", {
                done: section.texts.bytes(section.step.bytes_done),
                total: section.texts.bytes(section.step.bytes_total)
            }) : ""
        }
        QQC2.Label {
            objectName: "runSpeed"
            color: KanteStyle.mutedTextColor
            text: section.copying
                ? section.texts.t("run.speed", {speed: section.texts.bytes(section.step.bytes_per_s)}) : ""
        }
        QQC2.Label {
            objectName: "runLeft"
            color: KanteStyle.mutedTextColor
            visible: section.copying && section.step.left_s !== null
            text: visible ? section.texts.t("run.left", {time: section.texts.duration(section.step.left_s)}) : ""
        }
    }

    Repeater {
        model: section.targets

        ColumnLayout {
            id: bar

            required property var modelData
            required property int index

            Layout.fillWidth: true
            spacing: KanteStyle.unit(4)

            QQC2.Label {
                Layout.fillWidth: true
                text: section.texts.t("run.target", {n: bar.index + 1}) + "  " + bar.modelData.path
                elide: Text.ElideMiddle
                color: KanteStyle.mutedTextColor
            }
            KanteProgressBar {
                objectName: "runBar"
                Layout.fillWidth: true
                value: section.fraction
                indeterminate: section.step === null
            }
        }
    }
}
