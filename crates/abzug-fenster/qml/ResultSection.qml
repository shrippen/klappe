import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1: the end of a run. Green when every copy is right; otherwise red (or amber for files that
// were already in a target and differ) with the problems the run listed.
ColumnLayout {
    id: section

    required property var controller
    required property var texts
    signal again()

    readonly property var outcome: section.controller.outcomeJson === ""
        ? null : JSON.parse(section.controller.outcomeJson)
    readonly property string verdict: outcome === null ? "" : outcome.state
    readonly property var titleKeys: ({
        ok: "result.ok",
        conflict: "result.conflict",
        failed: "result.failed"
    })

    spacing: KanteStyle.unit(8)

    KanteCallout {
        objectName: "resultBanner"
        Layout.fillWidth: true
        visible: section.outcome !== null
        kind: section.verdict === "ok" ? KanteCallout.Kind.Ok
            : (section.verdict === "conflict" ? KanteCallout.Kind.Warn : KanteCallout.Kind.Danger)
        title: section.outcome === null ? ""
            : (section.outcome.error !== null
                ? section.texts.t("result.refused", {error: section.outcome.error})
                : section.texts.t(section.titleKeys[section.verdict], {
                    files: section.outcome.files,
                    size: section.texts.bytes(section.outcome.bytes)
                }))
        text: section.outcome === null || section.outcome.error !== null ? ""
            : section.texts.t("result.counts", {
                copied: section.outcome.copied,
                skipped: section.outcome.skipped,
                conflicts: section.outcome.conflicts,
                failures: section.outcome.failures
            })
    }

    KanteSectionLabel {
        Layout.fillWidth: true
        visible: section.outcome !== null && section.outcome.problems.length > 0
        text: section.texts.t("result.problems")
        rule: true
    }

    Repeater {
        model: section.outcome === null ? [] : section.outcome.problems

        QQC2.Label {
            required property string modelData

            objectName: "problem"
            Layout.fillWidth: true
            text: modelData
            wrapMode: Text.WrapAnywhere
            color: KanteStyle.negativeTextColor
        }
    }

    KanteButton {
        objectName: "again"
        text: section.texts.t("result.again")
        onClicked: section.again()
    }
}
