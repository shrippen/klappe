import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// K-61 (D-80): the locations module (the module bar, Ctrl+7). On the left the shooting
// locations, on the right the profile of the one chosen, its photos and what is shot there.
//
//  ┌ Sängersaal ────────┬────────────────────────────┐
//  │ Burghof            │ Name, Art, Adresse,        │
//  │                    │ Beschreibung, Ansprechp.   │
//  │                    │ [Übernehmen] [Löschen …]   │
//  │                    │ Sperrzeiten · Fotos ·      │
//  │                    │ Szenen · Spielorte         │
//  │ [ Neu… ]           │                            │
//  └────────────────────┴────────────────────────────┘
RowLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the list beside the profile.
    readonly property real listWidth: Kirigami.Units.gridUnit * 20
    /// The location the profile shows; "" for none.
    property string locationId: ""
    /// The form makes a new location instead of changing `location`.
    property bool creating: false

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var location: (project.locations || []).find(l => l.id === locationId) || null

    /// A scene of the list of scenes shot there was clicked.
    signal sceneRequested(string id, bool inBook)
    /// A scripted location was clicked.
    signal placeRequested(string id)

    function pick(id) {
        creating = false
        locationId = id
    }

    spacing: 0

    ManageList {
        id: list
        objectName: "locationRows"
        Layout.fillHeight: true
        Layout.preferredWidth: view.listWidth
        Layout.maximumWidth: view.listWidth
        Layout.margins: Kirigami.Units.smallSpacing
        texts: view.texts
        kind: "location"
        items: view.project.locations || []
        currentId: view.creating ? "" : view.locationId
        // A click on a row picks it.
        onCurrentIdChanged: {
            if (currentId !== "") {
                view.pick(currentId)
            }
            currentId = Qt.binding(() => view.creating ? "" : view.locationId)
        }
        onAddRequested: {
            view.locationId = ""
            view.creating = true
        }
    }

    Kirigami.Separator { Layout.fillHeight: true }

    KanteScrollArea {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.margins: Kirigami.Units.largeSpacing

        ColumnLayout {
            width: Math.min(parent.width, Kirigami.Units.gridUnit * 36)
            spacing: Kirigami.Units.largeSpacing

            LocationProfile {
                objectName: "locationProfile"
                visible: view.creating || view.location !== null
                Layout.fillWidth: true
                texts: view.texts
                controller: view.controller
                item: view.creating ? null : view.location
                persons: view.project.persons || []
                // A new location is shown in its profile afterwards.
                onDone: result => {
                    if (view.creating) {
                        view.pick(result)
                    }
                }
            }

            BlockedPane {
                objectName: "locationBlocked"
                visible: view.location !== null && !view.creating
                Layout.fillWidth: true
                texts: view.texts
                controller: view.controller
                kind: "Location"
                ownerId: view.locationId
                times: view.location ? view.location.blocked || [] : []
            }

            LocationPhotos {
                objectName: "locationPhotos"
                visible: view.location !== null
                Layout.fillWidth: true
                texts: view.texts
                controller: view.controller
                location: view.location
                folderUrl: view.project.folder ? view.project.folder.url : ""
            }

            LocationUses {
                objectName: "locationUses"
                visible: view.location !== null
                Layout.fillWidth: true
                texts: view.texts
                location: view.location
                scenes: (view.project.scenes || []).filter(s => s.location === view.locationId)
                onSceneRequested: (id, inBook) => view.sceneRequested(id, inBook)
                onPlaceRequested: id => view.placeRequested(id)
            }

            // Nothing chosen: say how to get a form.
            KanteEmptyState {
                objectName: "locationHint"
                visible: !view.creating && view.location === null
                Layout.fillWidth: true
                title: view.texts.t("locations.pick")
            }
        }
    }
}
