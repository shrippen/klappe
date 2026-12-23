import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// D-79: the version on view, a list to choose it from (the active one with a star) and the menu
// beside it: New, Copy, Rough plan, Split days, Rename, Make active, Delete.
RowLayout {
    id: row

    required property var texts
    /// The versions as `{ id, name, active }`.
    property var versions: []
    /// The id of the version on view.
    property string current: ""

    readonly property var chosen: versions.find(v => v.id === current) || null

    signal picked(string id)
    /// `what` is "new", "copy", "rough", "split", "rename", "activate" or "remove".
    signal asked(string what)

    spacing: Kirigami.Units.smallSpacing

    KanteComboBox {
        objectName: "versionBox"
        Layout.preferredWidth: Kirigami.Units.gridUnit * 14
        Accessible.name: row.texts.t("schedule.version")
        model: row.versions.map(v => (v.active ? "★ " : "") + v.name)
        currentIndex: row.versions.findIndex(v => v.id === row.current)
        onActivated: index => row.picked(row.versions[index].id)
    }
    KanteToolButton {
        id: button
        objectName: "versionMenuButton"
        text: "⋮"
        Accessible.name: row.texts.t("schedule.versionMenu")
        onClicked: menu.popup(button, 0, button.height)
    }

    QQC2.Menu {
        id: menu
        objectName: "versionMenu"

        KantePopupSkin { popup: menu }
        KanteMenuItem {
            objectName: "newVersion"
            text: row.texts.t("schedule.new")
            onTriggered: row.asked("new")
        }
        KanteMenuItem {
            objectName: "copyVersion"
            text: row.texts.t("schedule.copy")
            onTriggered: row.asked("copy")
        }
        KanteMenuItem {
            objectName: "roughVersion"
            text: row.texts.t("schedule.rough")
            onTriggered: row.asked("rough")
        }
        KanteMenuItem {
            objectName: "splitDays"
            text: row.texts.t("schedule.split")
            onTriggered: row.asked("split")
        }
        QQC2.MenuSeparator {}
        KanteMenuItem {
            objectName: "renameVersion"
            text: row.texts.t("schedule.rename")
            onTriggered: row.asked("rename")
        }
        KanteMenuItem {
            objectName: "activateVersion"
            text: row.texts.t("schedule.activate")
            enabled: row.chosen !== null && !row.chosen.active
            onTriggered: row.asked("activate")
        }
        QQC2.MenuSeparator {}
        KanteMenuItem {
            objectName: "removeVersion"
            text: row.texts.t("schedule.remove")
            destructive: true
            onTriggered: row.asked("remove")
        }
    }
}
