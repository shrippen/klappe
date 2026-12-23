import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// K-16: the recipients whose names go across the pages, from the team and typed besides.
ColumnLayout {
    id: form

    required property var texts
    required property PrintChoices choices
    /// A name is being typed.
    signal typed()

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("script.recipients") }
    KanteSwitch {
        objectName: "watermarked"
        text: form.texts.t("script.watermark")
        checked: form.choices.watermarked
        onToggled: {
            form.choices.watermarked = checked
            checked = Qt.binding(() => form.choices.watermarked)
        }
    }
    PrintCheckList {
        objectName: "recipients"
        Layout.fillWidth: true
        visible: form.choices.watermarked && form.choices.team.length > 0
        Accessible.name: form.texts.t("script.recipients")
        rows: form.choices.team.map(r => ({ name: r.name, text: r.note === "" ? r.name : r.name + " · " + r.note }))
        ticked: form.choices.ticked
        onToggled: (name, on) => form.choices.ticked = form.choices.listed(form.choices.ticked, name, on)
    }
    KanteTextField {
        objectName: "others"
        Layout.fillWidth: true
        visible: form.choices.watermarked
        placeholderText: form.texts.t("script.otherNames")
        Accessible.name: placeholderText
        text: form.choices.others
        onTextEdited: {
            form.typed()
            form.choices.others = text
        }
    }
}
