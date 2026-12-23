pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// K-38: the head and foot of the screenplay PDF. Each field mixes free text and placeholders;
// its button offers them and inserts one at the cursor. The form only holds what is typed:
// whoever uses it hands `values()` to the controller if `edited`.
//
//   Kopfzeile  [Links      {}] [Mitte      {}] [{seite}.   {}]
//   Fußzeile   [Links      {}] [Mitte      {}] [Rechts     {}]
//   [ ] Auch auf der ersten Seite                 (narrow: the fields one under the other)
ColumnLayout {
    id: form

    required property var texts
    /// The fields as `controller.pageLinesJson` names them, with what is typed.
    property var draft: ({})
    /// `{ name, token }` each.
    property var placeholders: []
    /// Something was changed since `fill`.
    property bool edited: false
    /// Below this width the fields of a row stand under each other.
    readonly property int narrowWidth: Kirigami.Units.gridUnit * 20
    /// New values came in: the fields take them.
    signal filled()
    /// Something was typed or switched.
    signal changed()

    /// Takes `json`, as `controller.pageLinesJson` words it.
    function fill(json) {
        const lines = JSON.parse(json)
        placeholders = lines.placeholders
        delete lines.placeholders
        draft = lines
        edited = false
        filled()
    }

    function values() {
        return JSON.stringify(draft)
    }

    function keep(key, value) {
        if (draft[key] === value) {
            return
        }
        draft[key] = value
        edited = true
        changed()
    }

    // At the cursor, in place of a selection.
    function insert(field, token) {
        if (field.selectedText !== "") {
            field.remove(field.selectionStart, field.selectionEnd)
        }
        field.insert(field.cursorPosition, token)
        field.forceActiveFocus()
    }

    spacing: Kirigami.Units.smallSpacing
    // A wider neighbour in the dialog must not push the buttons out of it.
    Layout.maximumWidth: parent ? parent.width : -1

    Repeater {
        model: [{ key: "top", label: "pageLines.head" }, { key: "bottom", label: "pageLines.foot" }]

        ColumnLayout {
            id: line
            required property var modelData

            Layout.fillWidth: true
            spacing: 0

            KanteSectionLabel { text: form.texts.t(line.modelData.label) }

            GridLayout {
                Layout.fillWidth: true
                columns: form.width < form.narrowWidth ? 1 : 3
                columnSpacing: Kirigami.Units.smallSpacing
                rowSpacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: ["left", "center", "right"]

                    RowLayout {
                        id: place
                        required property string modelData
                        readonly property string key: line.modelData.key + "_" + modelData
                        readonly property string name: form.texts.t("pageLines.field", {
                            line: form.texts.t(line.modelData.label),
                            place: form.texts.t("pageLines." + modelData)
                        })

                        Layout.fillWidth: true
                        spacing: 0

                        KanteTextField {
                            id: field
                            objectName: place.key
                            Layout.fillWidth: true
                            // Equal shares whatever the texts are.
                            Layout.preferredWidth: Kirigami.Units.gridUnit * 4
                            placeholderText: form.texts.t("pageLines." + place.modelData)
                            Accessible.name: place.name
                            text: form.draft[place.key] || ""
                            onTextChanged: form.keep(place.key, text)

                            Connections {
                                target: form
                                // Typing drops the binding above.
                                function onFilled() {
                                    field.text = form.draft[place.key] || ""
                                    // A long text shows its start, not its end.
                                    field.cursorPosition = 0
                                }
                            }
                        }
                        KanteToolButton {
                            id: button
                            objectName: place.key + "_insert"
                            text: "{ }"
                            Accessible.name: form.texts.t("pageLines.insert", { field: place.name })
                            QQC2.ToolTip.text: Accessible.name
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                            onClicked: {
                                placeholderMenu.target = field
                                placeholderMenu.popup(button, 0, button.height)
                            }
                        }
                    }
                }
            }
        }
    }

    KanteSwitch {
        id: firstPage
        objectName: "firstPage"
        text: form.texts.t("pageLines.firstPage")
        checked: form.draft.first_page === true
        onToggled: form.keep("first_page", checked)

        Connections {
            target: form
            function onFilled() { firstPage.checked = form.draft.first_page === true }
        }
    }

    QQC2.Menu {
        id: placeholderMenu
        objectName: "placeholders"
        /// The field whose button was pressed.
        property Item target: null

        KantePopupSkin { popup: placeholderMenu }

        Instantiator {
            model: form.placeholders
            delegate: KanteMenuItem {
                required property var modelData
                objectName: "insert." + modelData.name
                text: form.texts.t("pageLines.menu." + modelData.name)
                onTriggered: form.insert(placeholderMenu.target, modelData.token)
            }
            onObjectAdded: (index, object) => placeholderMenu.insertItem(index, object)
            onObjectRemoved: (index, object) => placeholderMenu.removeItem(object)
        }
    }
}
