import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData

// Adds a location or changes its name, size, venue (room or open air, D-58), room height
// (rooms only) and place on Earth (LH-02, LH-90, LH-52, D-08). The set drawn there stays.
EditorPane {
    id: form

    // Clicking a scripted location here asks for it.
    signal placeRequested(string id)

    // The venues the model names, the first being a new location's.
    readonly property var venues: ChoiceData.of(controller.choicesJson).venue
    readonly property bool indoor: venues[venueBox.currentIndex] === "indoor"

    // What a new location starts with, in metres.
    readonly property real defaultWidth: 10
    readonly property real defaultDepth: 8
    readonly property real defaultHeight: 2.6

    title: texts.t(item ? "location.edit" : "location.new")
    applyText: texts.t(item ? "form.apply" : "form.add")
    canApply: nameField.text.trim() !== ""
    removeQuestion: item ? question(asking) : ""

    // The session counts what the delete changes; `asking` is a parameter so the binding asks
    // again when the question opens.
    function question(asking) {
        return controller.removeLocationAsk(item.id)
    }

    values: function () {
        return [item.name, item.width, item.depth, item.height, item.venue, item.latitude, item.longitude, item.north]
    }

    load: function () {
        nameField.text = item ? item.name : ""
        widthField.text = texts.num(item ? item.width : defaultWidth, 2)
        depthField.text = texts.num(item ? item.depth : defaultDepth, 2)
        heightField.text = texts.num(item ? item.height : defaultHeight, 2)
        // An indoor location has no `venue` in the overview, like the file.
        venueBox.currentIndex = venues.indexOf(item && item.venue ? item.venue : venues[0])
        latitudeField.text = item && item.latitude != null ? texts.exact(item.latitude) : ""
        longitudeField.text = item && item.longitude != null ? texts.exact(item.longitude) : ""
        northField.text = item && item.latitude != null ? texts.exact(item.north) : ""
    }

    // A new location starts with this name and venue (the empty state of a scene without a
    // location, D-21).
    function preset(name, venue) {
        nameField.text = name
        venueBox.currentIndex = venues.indexOf(venue)
    }

    function venueText() {
        return venues[venueBox.currentIndex]
    }

    // The place as the controller takes it: latitude, longitude and north as typed.
    function site() {
        return JSON.stringify([latitudeField.text, longitudeField.text, northField.text])
    }

    submit: function () {
        if (!item) {
            return controller.addLocation(nameField.text, venueText(), widthField.text, depthField.text, heightField.text, site())
        }
        return controller.editLocation(item.id, nameField.text, venueText(), widthField.text, depthField.text, heightField.text, site())
    }
    remove: function () { return controller.removeLocation(item.id) }

    KanteSectionLabel { text: form.texts.t("location.name") }
    KanteTextField {
        id: nameField
        objectName: "nameField"
        Layout.fillWidth: true
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            KanteSectionLabel { text: form.texts.t("location.width") }
            KanteTextField {
                id: widthField
                objectName: "widthField"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhFormattedNumbersOnly
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            KanteSectionLabel { text: form.texts.t("location.depth") }
            KanteTextField {
                id: depthField
                objectName: "depthField"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhFormattedNumbersOnly
            }
        }
    }
    KanteSectionLabel { text: form.texts.t("location.venue") }
    KanteSegmented {
        id: venueBox
        objectName: "venueBox"
        model: form.venues.map(v => form.texts.t("location." + v))
    }
    KanteSectionLabel {
        visible: form.indoor
        text: form.texts.t("location.height")
    }
    KanteTextField {
        id: heightField
        objectName: "roomHeightField"
        visible: form.indoor
        Layout.fillWidth: true
        inputMethodHints: Qt.ImhFormattedNumbersOnly
    }
    RowLayout {
        Layout.fillWidth: true
        spacing: Kirigami.Units.largeSpacing

        ColumnLayout {
            Layout.fillWidth: true
            KanteSectionLabel { text: form.texts.t("location.latitude") }
            KanteTextField {
                id: latitudeField
                objectName: "latitudeField"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhFormattedNumbersOnly
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            KanteSectionLabel { text: form.texts.t("location.longitude") }
            KanteTextField {
                id: longitudeField
                objectName: "longitudeField"
                Layout.fillWidth: true
                inputMethodHints: Qt.ImhFormattedNumbersOnly
            }
        }
    }
    KanteSectionLabel { text: form.texts.t("location.north") }
    KanteTextField {
        id: northField
        objectName: "northField"
        Layout.fillWidth: true
        inputMethodHints: Qt.ImhFormattedNumbersOnly
    }
    KanteCallout {
        Layout.fillWidth: true
        kind: KanteCallout.Kind.Info
        text: form.texts.t("location.sunHint")
    }

    KanteSectionLabel {
        visible: form.item !== null
        text: form.texts.t("location.places")
    }
    Flow {
        objectName: "placeChips"
        Layout.fillWidth: true
        visible: form.item !== null
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: form.item ? form.item.places || [] : []
            delegate: KanteChip {
                required property var modelData
                objectName: "placeChip"
                choice: true
                text: modelData.name
                onClicked: form.placeRequested(modelData.id)
            }
        }
    }
    QQC2.Label {
        objectName: "noPlaces"
        Layout.fillWidth: true
        visible: form.item !== null && (form.item.places || []).length === 0
        color: KanteStyle.mutedTextColor
        text: form.texts.t("location.noPlaces")
    }
}
