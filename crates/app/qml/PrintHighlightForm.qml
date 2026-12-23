import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// K-15: the figures whose speeches get a colour each in the PDF, any number of them.
ColumnLayout {
    id: form

    required property var texts
    required property PrintChoices choices
    /// The characters with a reply, `{ name, replies }` each.
    property var figures: []
    /// The colours as `highlightColors` has them; given out again from the first.
    property var colors: []

    spacing: Kirigami.Units.smallSpacing

    function colorOf(name) {
        const at = choices.highlight.indexOf(name)
        return at < 0 || colors.length === 0 ? "" : colors[at % colors.length]
    }

    KanteSectionLabel { text: form.texts.t("script.highlight") }
    KanteCallout {
        Layout.fillWidth: true
        visible: form.figures.length === 0
        text: form.texts.t("error.noReplies")
    }
    PrintCheckList {
        objectName: "highlight"
        Layout.fillWidth: true
        visible: form.figures.length > 0
        Accessible.name: form.texts.t("script.highlight")
        rows: form.figures.map(f => ({ name: f.name, text: f.name + " (" + f.replies + ")" }))
        ticked: form.choices.highlight
        colorOf: name => form.colorOf(name)
        onToggled: (name, on) => form.choices.highlight = form.choices.listed(form.choices.highlight, name, on)
    }
}
