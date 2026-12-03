import QtQuick

// The commands of the shot area as palette commands (LH-70, LH-74, LH-76): new, copy, delete,
// add a version, renumber, choose and remove the storyboard picture. Copy, version, renumber
// and removing the picture run here; new, delete and choosing a picture need the shot area's
// dialogs, so the window is asked (`requested`). All but new and renumber need a selected shot.
Item {
    id: commands

    required property var texts
    required property var controller
    property bool locked: false
    /// AppHeader's `keyName`: a sequence as the keyboard of the language names it.
    property var keyName: sequence => sequence

    /// "new", "delete" or "image" is asked for.
    signal requested(string what)

    readonly property alias newAction: actNew
    readonly property alias copyAction: actCopy
    readonly property alias deleteAction: actDelete
    readonly property alias versionAction: actVersion
    readonly property alias renumberAction: actRenumber
    readonly property alias imageAction: actImage
    readonly property alias imageRemoveAction: actImageRemove
    /// In the order of the palette.
    readonly property var actions: [actNew, actCopy, actDelete, actVersion, actRenumber, actImage, actImageRemove]

    readonly property bool open: controller.loaded && !locked
    readonly property string shot: controller.selectedShot || ""
    readonly property bool chosen: open && shot !== ""
    // The selected shot has a storyboard picture; the list changes with every edit.
    readonly property bool hasImage: {
        if (!chosen || !controller.shotsJson) {
            return false
        }
        const row = JSON.parse(controller.shotsJson).find(s => s.id === shot)
        return !!row && !!row.image
    }

    visible: false
    width: 0
    height: 0

    CommandAction {
        id: actNew
        cmd: "shot.new"
        group: "shot"
        text: commands.texts.t("shot.new")
        // The shot area owns the key; the palette only names it.
        keys: commands.keyName("S")
        enabled: commands.open
        onTriggered: commands.requested("new")
    }
    CommandAction {
        id: actCopy
        cmd: "shot.copy"
        group: "shot"
        text: commands.texts.t("shot.copy")
        enabled: commands.chosen
        onTriggered: commands.controller.copyShot(commands.shot)
    }
    CommandAction {
        id: actDelete
        cmd: "shot.delete"
        group: "shot"
        text: commands.texts.t("shot.delete")
        enabled: commands.chosen
        onTriggered: commands.requested("delete")
    }
    CommandAction {
        id: actVersion
        cmd: "shot.version"
        group: "shot"
        text: commands.texts.t("shot.version")
        enabled: commands.chosen
        onTriggered: commands.controller.versionShot(commands.shot)
    }
    CommandAction {
        id: actRenumber
        cmd: "shot.renumber"
        group: "shot"
        text: commands.texts.t("shot.renumber")
        enabled: commands.open
        onTriggered: commands.controller.renumberShots()
    }
    CommandAction {
        id: actImage
        cmd: "shot.imagePick"
        group: "shot"
        text: commands.texts.t("shot.imagePick")
        enabled: commands.chosen
        onTriggered: commands.requested("image")
    }
    CommandAction {
        id: actImageRemove
        cmd: "shot.imageRemove"
        group: "shot"
        text: commands.texts.t("shot.imageRemove")
        enabled: commands.hasImage
        onTriggered: commands.controller.setShotImage(commands.shot, "")
    }
}
