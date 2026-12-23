import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// N-54: the agencies. On the left their names, on the right the contact of the one chosen.
RowLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the list beside the form.
    readonly property real listWidth: Kirigami.Units.gridUnit * 20
    property string agencyId: ""
    property bool creating: false

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var agency: (project.agencies || []).find(a => a.id === agencyId) || null

    spacing: 0

    NamedList {
        objectName: "agencyList"
        Layout.fillHeight: true
        Layout.preferredWidth: view.listWidth
        Layout.maximumWidth: view.listWidth
        Layout.margins: Kirigami.Units.smallSpacing
        texts: view.texts
        rows: view.project.agencies || []
        currentId: view.creating ? "" : view.agencyId
        prefix: "agency."
        emptyText: view.texts.t("team.noAgencies")
        onPicked: id => {
            view.creating = false
            view.agencyId = id
        }
        onNewRequested: {
            view.agencyId = ""
            view.creating = true
        }
    }

    Kirigami.Separator { Layout.fillHeight: true }

    KanteScrollArea {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.margins: Kirigami.Units.largeSpacing

        ColumnLayout {
            width: Math.min(parent.width, Kirigami.Units.gridUnit * 32)

            AgencyEditor {
                id: form
                objectName: "agencyForm"
                visible: view.creating || view.agency !== null
                Layout.fillWidth: true
                texts: view.texts
                controller: view.controller
                item: view.creating ? null : view.agency
                onDone: result => {
                    if (view.creating) {
                        view.creating = false
                        view.agencyId = result
                    }
                }
            }
            KanteEmptyState {
                visible: !form.visible
                Layout.fillWidth: true
                title: view.texts.t("team.pickAgency")
            }
        }
    }
}
