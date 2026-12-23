import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// K-43: the project's strands: rename (Enter or leaving the field), colour, order, delete (the
// question says on how many scenes it is) and a field that adds one.
//
//  ┌ Stränge verwalten ─────────────┐
//  │ [Liebe        ]  ↑ ↓ ×         │
//  │ ■ ■ ■ ■ ■ ■ ■                  │
//  │ [Neuer Strang …          ]     │
//  └────────────────────────────────┘
KanteDialog {
    id: dialog

    required property var texts
    required property var controller
    /// `[{ id, name, color, scenes }]` in their order.
    property var strands: []

    /// Why the last change was refused; empty after one that went through.
    property string refused: ""
    /// Counts refused renames, so a field snaps back to the name of the model.
    property int snaps: 0
    /// The most of the window's height the dialog takes; more strands scroll.
    readonly property real windowShare: 0.9

    objectName: "strandDialog"
    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    title: texts.t("strand.title")
    standardButtons: QQC2.Dialog.Close
    rejectText: texts.t("menu.close")
    height: QQC2.Overlay.overlay ? Math.min(implicitHeight, QQC2.Overlay.overlay.height * windowShare)
                                 : implicitHeight

    onAboutToShow: refused = ""

    // A refusal's text is the status line's; the reason belongs in the dialog.
    function edit(change) {
        if (controller.editStrand(JSON.stringify(change))) {
            refused = ""
            return true
        }
        refused = controller.status
        controller.clearStatus()
        snaps++
        return false
    }

    function add() {
        if (field.text.trim() !== "" && edit({ AddStrand: { name: field.text, scene: null } })) {
            field.text = ""
        }
    }

    // The rows follow in place, so a click on a button survives the new list of a rename.
    ListModel { id: rows }

    function follow() {
        ListRows.follow(rows, strands.map(s => ({ key: s.id, label: s.name, colorName: s.color, count: s.scenes })))
    }

    onStrandsChanged: follow()
    Component.onCompleted: follow()

    QQC2.ScrollView {
        id: scroll
        // Room for the ring around a chosen colour.
        padding: Kirigami.Units.smallSpacing
        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            width: scroll.availableWidth
            spacing: Kirigami.Units.smallSpacing

            Repeater {
                model: rows
                delegate: ColumnLayout {
                    id: row

                    required property string key
                    required property string label
                    required property string colorName
                    required property int count
                    required property int index

                    objectName: "strandRow_" + key
                    Layout.fillWidth: true
                    spacing: Kirigami.Units.smallSpacing

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        KanteTextField {
                            objectName: "strandName"
                            Layout.fillWidth: true
                            Layout.minimumWidth: 0
                            Accessible.name: dialog.texts.t("strand.name")
                            text: { dialog.snaps; return row.label }
                            onEditingFinished: {
                                if (text !== row.label) {
                                    dialog.edit({ EditStrand: { id: row.key, name: text, color: row.colorName } })
                                }
                            }
                        }
                        KanteToolButton {
                            objectName: "strandUp"
                            display: QQC2.AbstractButton.IconOnly
                            icon.name: "go-up"
                            text: dialog.texts.t("strand.up", { name: row.label })
                            Accessible.name: text
                            enabled: row.index > 0
                            onClicked: dialog.edit({ MoveStrand: { id: row.key, index: row.index - 1 } })
                        }
                        KanteToolButton {
                            objectName: "strandDown"
                            display: QQC2.AbstractButton.IconOnly
                            icon.name: "go-down"
                            text: dialog.texts.t("strand.down", { name: row.label })
                            Accessible.name: text
                            enabled: row.index < rows.count - 1
                            onClicked: dialog.edit({ MoveStrand: { id: row.key, index: row.index + 1 } })
                        }
                        KanteToolButton {
                            objectName: "strandRemove"
                            display: QQC2.AbstractButton.IconOnly
                            icon.name: "window-close"
                            text: dialog.texts.t("strand.remove", { name: row.label })
                            Accessible.name: text
                            onClicked: question.ask(row.key, row.label, row.count)
                        }
                    }
                    KanteSwatchPicker {
                        objectName: "strandColor"
                        Accessible.name: dialog.texts.t("strand.color")
                        colors: KanteStyle.labels.map(n => KanteStyle.labelColor(n))
                        names: KanteStyle.labels.map(n => dialog.texts.t("color." + n))
                        currentIndex: KanteStyle.labels.indexOf(row.colorName)
                        onPicked: index => dialog.edit({ EditStrand: { id: row.key, name: row.label,
                                                                       color: KanteStyle.labels[index] } })
                    }
                }
            }

            QQC2.Label {
                objectName: "strandNone"
                Layout.fillWidth: true
                visible: dialog.strands.length === 0
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: dialog.texts.t("strand.none")
            }

            KanteCallout {
                objectName: "strandError"
                Layout.fillWidth: true
                visible: dialog.refused !== ""
                kind: KanteCallout.Kind.Danger
                text: dialog.refused
            }

            KanteTextField {
                id: field
                objectName: "strandAddField"
                Layout.fillWidth: true
                placeholderText: dialog.texts.t("strand.new")
                Accessible.name: dialog.texts.t("strand.name")
                onAccepted: dialog.add()
                onTextEdited: dialog.refused = ""
            }
        }
    }

    KanteDialog {
        id: question
        objectName: "strandQuestion"

        property string strand: ""
        property string name: ""
        property int count: 0

        function ask(strand, name, count) {
            question.strand = strand
            question.name = name
            question.count = count
            open()
        }

        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        destructive: true
        title: dialog.texts.t("strand.removeTitle")
        acceptText: dialog.texts.t("strand.delete")
        rejectText: dialog.texts.t("form.cancel")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        onAccepted: dialog.edit({ RemoveStrand: { id: strand } })

        QQC2.Label {
            objectName: "strandQuestionText"
            width: parent ? parent.width : implicitWidth
            wrapMode: Text.Wrap
            color: KanteStyle.textColor
            text: dialog.texts.t(question.count === 0 ? "strand.removeText.none"
                                 : question.count === 1 ? "strand.removeText.one" : "strand.removeText",
                                 { name: question.name, count: question.count })
        }
    }
}
