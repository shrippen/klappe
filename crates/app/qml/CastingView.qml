import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// D-26, D-80 (planung/DESIGN.md): the casting module (the module bar, Ctrl+5). On the left the
// roles, on the right the role chosen: its profile and its casting as two tabs. The tab stays when
// another role is chosen.
//
//  ┌ ROLLEN ───────────┬───────────────────────────────┐
//  │ 1 Anna  Lena Weber │ [Profil] [Besetzung]          │
//  │ 2 Bert  2 Vorsch.  │ Anna · Cast-Nummer …          │
//  └────────────────────┴───────────────────────────────┘
RowLayout {
    id: view

    required property var texts
    required property var controller

    /// The width of the list beside the form.
    readonly property real listWidth: Kirigami.Units.gridUnit * 20
    /// The role the form shows; "" for none.
    property string roleId: ""

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var role: (project.characters || []).find(c => c.id === roleId) || null
    readonly property var casting: (project.castings || []).find(k => k.character === roleId) || null

    spacing: 0

    CastingList {
        objectName: "roleList"
        Layout.fillHeight: true
        Layout.preferredWidth: view.listWidth
        Layout.maximumWidth: view.listWidth
        Layout.margins: Kirigami.Units.smallSpacing
        texts: view.texts
        controller: view.controller
        currentId: view.roleId
        onPicked: id => view.roleId = id
    }

    Kirigami.Separator { Layout.fillHeight: true }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.fillHeight: true
        Layout.margins: Kirigami.Units.largeSpacing

        KanteTabBar {
            id: tabs
            objectName: "roleTabs"
            visible: view.role !== null
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 36
            accessibleName: view.texts.t("casting.tabs")
            model: [view.texts.t("casting.tabProfile"), view.texts.t("casting.tabCast")]
            // The module opens on the casting, as before the profile (K-60).
            currentIndex: 1
        }
        RoleProfileEditor {
            objectName: "profileForm"
            visible: view.role !== null && tabs.currentIndex === 0
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 36
            texts: view.texts
            controller: view.controller
            role: view.role
            folderUrl: view.project.folder ? view.project.folder.url : ""
        }
        CastingEditor {
            objectName: "roleForm"
            visible: view.role !== null && tabs.currentIndex === 1
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 36
            texts: view.texts
            controller: view.controller
            role: view.role
            casting: view.casting
            persons: view.project.persons || []
            locked: view.project.numbers_locked === true
        }

        // Nothing chosen: say how to get a form.
        KanteEmptyState {
            objectName: "roleHint"
            visible: view.role === null
            Layout.fillWidth: true
            Layout.maximumWidth: Kirigami.Units.gridUnit * 24
            title: view.texts.t("casting.pick")
        }
        Item { Layout.fillHeight: true }
    }
}
