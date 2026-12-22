import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData
import "SetData.js" as SetData

// The data sheet from the set (E-19 to E-23, LF-45, LF-74): the shooting days the phones
// recorded and what Klappe sets for them, the field template, lenses and filters. The phones
// read the changes at their next sync. A change Klappe refuses (a name that is empty, Klappe's
// own file that cannot be read) shows its reason under the days.
ColumnLayout {
    id: sheet

    required property var texts
    required property var controller

    readonly property var view: SetData.view(controller.fromSetJson)
    readonly property var config: SetData.config(controller.fromSetConfigJson)
    readonly property var choices: ChoiceData.of(controller.choicesJson)

    /// Why the last change was refused; empty after one that went through.
    property string refused: ""

    // A refusal's text is the status line's; the reason belongs beside the change.
    function send(action) {
        if (controller.editSet(JSON.stringify(action))) {
            refused = ""
            return
        }
        refused = controller.status
        controller.clearStatus()
    }

    spacing: Kirigami.Units.largeSpacing

    QQC2.Label {
        objectName: "setHint"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: sheet.texts.t("set.hint")
    }

    SetDays {
        objectName: "setDays"
        Layout.fillWidth: true
        texts: sheet.texts
        view: sheet.view
    }

    KanteCallout {
        objectName: "setError"
        Layout.fillWidth: true
        visible: sheet.refused !== ""
        kind: KanteCallout.Kind.Danger
        text: sheet.refused
    }

    SetTemplate {
        objectName: "setTemplate"
        Layout.fillWidth: true
        texts: sheet.texts
        fields: sheet.config.fields
        levels: sheet.choices.fieldLevel
        kinds: sheet.choices.fieldKind
        onEdit: action => sheet.send(action)
    }
    SetLenses {
        objectName: "setLenses"
        Layout.fillWidth: true
        texts: sheet.texts
        lenses: sheet.config.lenses
        optics: sheet.choices.optics
        onEdit: action => sheet.send(action)
    }
    SetFilters {
        objectName: "setFilters"
        Layout.fillWidth: true
        texts: sheet.texts
        filters: sheet.config.filters
        onEdit: action => sheet.send(action)
    }
    SetGone {
        objectName: "setGoneList"
        Layout.fillWidth: true
        texts: sheet.texts
        gone: sheet.config.gone
        onEdit: action => sheet.send(action)
    }
}
