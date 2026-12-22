pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// K-61: what is shot at a location: its scenes and the scripted locations (Spielorte), each a
// way there.
ColumnLayout {
    id: uses

    required property var texts
    property var location: null
    /// The rows of the scenes shot there.
    property var scenes: []

    signal sceneRequested(string id, bool inBook)
    signal placeRequested(string id)

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: uses.texts.t("locations.scenes") }
    Flow {
        objectName: "sceneChips"
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: uses.scenes
            delegate: KanteChip {
                required property var modelData
                objectName: "scene." + modelData.id
                choice: true
                text: modelData.number + " " + modelData.heading
                onClicked: uses.sceneRequested(modelData.id, modelData.inBook)
            }
        }
    }
    QQC2.Label {
        visible: uses.scenes.length === 0
        color: KanteStyle.mutedTextColor
        text: uses.texts.t("locations.noScenes")
    }

    KanteSectionLabel { text: uses.texts.t("location.places") }
    Flow {
        objectName: "placeChips"
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        Repeater {
            model: uses.location ? uses.location.places || [] : []
            delegate: KanteChip {
                required property var modelData
                objectName: "place." + modelData.id
                choice: true
                text: modelData.name
                onClicked: uses.placeRequested(modelData.id)
            }
        }
    }
    QQC2.Label {
        visible: uses.location !== null && (uses.location.places || []).length === 0
        color: KanteStyle.mutedTextColor
        text: uses.texts.t("location.noPlaces")
    }
}
