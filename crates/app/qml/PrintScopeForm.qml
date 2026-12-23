pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// K-12: what is printed: the whole book, scenes or pages by their printed numbers, the sides
// of a character, or the pages changed since the last locked version.
ColumnLayout {
    id: form

    required property var texts
    required property PrintChoices choices
    /// The characters with a reply, `{ name, replies }` each.
    property var figures: []
    readonly property var scopes: ["book", "scenes", "pages", "sides", "changed"]
    /// A list is being typed.
    signal typed()

    spacing: Kirigami.Units.smallSpacing

    function pickScope(index) {
        choices.selection = scopes[index] === "sides" && figures.length > 0 ? figures[0].name : ""
        choices.scope = scopes[index]
    }

    KanteSectionLabel { text: form.texts.t("script.scope") }
    // A box, not a segment control: five entries are wider than the column.
    KanteComboBox {
        objectName: "scope"
        Layout.fillWidth: true
        Accessible.name: form.texts.t("script.scope")
        model: form.scopes.map(k => form.texts.t("script.scope" + k.charAt(0).toUpperCase() + k.slice(1)))
        readonly property int chosen: form.scopes.indexOf(form.choices.scope)
        onChosenChanged: currentIndex = chosen
        Component.onCompleted: currentIndex = chosen
        onActivated: index => form.pickScope(index)
    }
    KanteTextField {
        objectName: "selection"
        Layout.fillWidth: true
        visible: form.choices.scope === "scenes" || form.choices.scope === "pages"
        placeholderText: form.texts.t(form.choices.scope === "scenes" ? "script.scenesHint" : "script.pagesHint")
        Accessible.name: placeholderText
        text: form.choices.selection
        onTextEdited: {
            // Told first: the new list must not be laid out at once.
            form.typed()
            form.choices.selection = text
        }
    }
    KanteComboBox {
        id: figureBox
        objectName: "figure"
        Layout.fillWidth: true
        visible: form.choices.scope === "sides" && form.figures.length > 0
        Accessible.name: form.texts.t("script.figure")
        model: form.figures.map(f => f.name + " (" + f.replies + ")")

        // Set, not bound: the box assigns its index itself on a new model and on a choice.
        readonly property int chosen: form.figures.findIndex(f => f.name === form.choices.selection)
        onChosenChanged: currentIndex = chosen
        onModelChanged: currentIndex = chosen
        onActivated: index => form.choices.selection = form.figures[index].name
    }
}
