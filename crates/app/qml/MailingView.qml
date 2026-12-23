import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// N-54: the distribution lists. On the left their names, on the right the one chosen with its
// members.
RowLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the list beside the form.
    readonly property real listWidth: Kirigami.Units.gridUnit * 20
    property string listId: ""
    property bool creating: false

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var mailing: (project.lists || []).find(l => l.id === listId) || null

    spacing: 0

    NamedList {
        objectName: "mailingList"
        Layout.fillHeight: true
        Layout.preferredWidth: view.listWidth
        Layout.maximumWidth: view.listWidth
        Layout.margins: Kirigami.Units.smallSpacing
        texts: view.texts
        rows: view.project.lists || []
        currentId: view.creating ? "" : view.listId
        prefix: "list."
        emptyText: view.texts.t("team.noLists")
        onPicked: id => {
            view.creating = false
            view.listId = id
        }
        onNewRequested: {
            view.listId = ""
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
            spacing: Kirigami.Units.largeSpacing

            MailingEditor {
                id: form
                objectName: "mailingForm"
                visible: view.creating || view.mailing !== null
                Layout.fillWidth: true
                texts: view.texts
                controller: view.controller
                item: view.creating ? null : view.mailing
                persons: view.project.persons || []
                agencies: view.project.agencies || []
                onDone: result => {
                    if (view.creating) {
                        view.creating = false
                        view.listId = result
                    }
                }
            }
            KanteEmptyState {
                visible: !form.visible
                Layout.fillWidth: true
                title: view.texts.t("team.pickList")
            }
        }
    }
}
