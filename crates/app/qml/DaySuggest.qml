import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The story days under the sheet's field (K-24), as the choices under a line of the script:
// those that start with what is typed. Down and Up mark one, Enter or a click takes it, Esc
// closes; Enter with none marked keeps the typed text.
QQC2.Popup {
    id: pop

    required property var field
    required property var texts
    /// Every day on offer, in the order shown.
    required property var days

    property int marked: -1
    property bool dismissed: false

    readonly property var options: {
        const typed = field.text.trim().toLowerCase()
        const found = days.filter(d => d.toLowerCase().startsWith(typed))
        return found.some(d => d.toLowerCase() === typed) ? [] : found
    }
    signal picked(string day)

    function move(delta) {
        dismissed = false
        marked = Math.max(0, Math.min(options.length - 1, marked + delta))
    }

    /// Takes the marked day; false when none is marked.
    function take() {
        if (!visible || marked < 0 || marked >= options.length) {
            return false
        }
        picked(options[marked])
        return true
    }

    parent: field
    y: field.height
    width: Kirigami.Units.gridUnit * 10
    padding: Kirigami.Units.smallSpacing
    margins: 0
    // The field keeps the keys and the focus.
    focus: false
    closePolicy: QQC2.Popup.NoAutoClose
    visible: field.activeFocus && !dismissed && options.length > 0

    onOptionsChanged: marked = -1

    KantePopupSkin { popup: pop }

    contentItem: Column {
        Accessible.role: Accessible.List
        Accessible.name: pop.texts.t("sheet.storyDaySuggestions")
        Repeater {
            model: pop.options
            delegate: KanteListRow {
                required property string modelData
                required property int index
                objectName: "day." + index
                width: pop.availableWidth
                density: KanteListRow.Density.Compact
                rule: false
                focusOnClick: false
                text: modelData
                selected: index === pop.marked
                onClicked: pop.picked(modelData)
            }
        }
    }
}
