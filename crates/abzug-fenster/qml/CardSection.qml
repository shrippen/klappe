import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// F1/F2: the card. The volumes found stand in a list, any folder can be chosen; the name
// (the volume's folder) can be changed, it goes into the template as {karte}.
ColumnLayout {
    id: section

    required property var controller
    required property var texts
    required property bool locked
    signal pickFolder()

    readonly property var card: JSON.parse(controller.cardJson)
    readonly property var found: JSON.parse(controller.cardsJson)

    spacing: KanteStyle.unit(8)

    KanteSectionLabel {
        Layout.fillWidth: true
        text: section.texts.t("card.title")
        rule: true
    }

    RowLayout {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        KanteComboBox {
            id: combo
            objectName: "cardCombo"
            Layout.fillWidth: true
            enabled: !section.locked && section.found.length > 0
            model: section.found
            textRole: "name"
            displayText: section.card ? section.card.name : section.texts.t("card.pick")
            currentIndex: section.card
                ? section.found.findIndex(c => c.path === section.card.path) : -1
            onActivated: index => section.controller.chooseCard(section.found[index].path)
        }
        KanteButton {
            objectName: "cardFolder"
            text: section.texts.t("card.folder")
            enabled: !section.locked
            onClicked: section.pickFolder()
        }
    }

    QQC2.Label {
        objectName: "cardNone"
        Layout.fillWidth: true
        visible: section.card === null
        text: section.texts.t("card.none")
        wrapMode: Text.WordWrap
        color: KanteStyle.mutedTextColor
    }

    RowLayout {
        Layout.fillWidth: true
        visible: section.card !== null
        spacing: KanteStyle.unit(8)

        KanteTextField {
            objectName: "cardName"
            Layout.fillWidth: true
            enabled: !section.locked
            placeholderText: section.texts.t("card.name")
            text: section.card ? section.card.name : ""
            onTextEdited: section.controller.setCardName(text)
        }
        QQC2.Label {
            objectName: "cardCount"
            text: section.card
                ? section.texts.t("card.count", {
                    files: section.card.files,
                    size: section.texts.bytes(section.card.bytes)
                }) : ""
        }
    }
}
