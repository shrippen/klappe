import QtQuick

// The 3D view as commands: menu, palette and keys. Plan or 3D (J), the walls cut at the chest
// (Y, LH-98) and the look through the selected shot's camera (LH-99). The controller keeps what
// the view shows; the checkmarks follow it.
Item {
    id: free

    required property var texts
    required property var controller
    property bool locked: false

    readonly property alias freeAction: actFree
    readonly property alias wallCutAction: actWallCut
    readonly property alias throughAction: actThrough
    /// In the order of the palette.
    readonly property var actions: [actFree, actWallCut, actThrough]

    visible: false
    width: 0
    height: 0

    // Plan or 3D (J): the controller keeps which one shows.
    CommandAction {
        id: actFree
        cmd: "view.free"
        group: "view"
        text: free.texts.t("view.free")
        shortcut: "J"
        keys: "J"
        checkable: true
        enabled: free.controller.loaded && !free.locked
        onToggled: free.controller.toggleView()
    }
    // What the 3D view has on, as words (`freeLook`): "cut", "camera". It asks again whenever the
    // 3D picture is made again, and after any change of the session (another plan, undo): those
    // can end the look through a camera without a 3D command.
    readonly property string look: {
        free.controller.freeRevision
        free.controller.sessionRevision
        free.controller.viewFree
        return typeof free.controller.freeLook === "function" ? free.controller.freeLook("") : ""
    }
    // Walls cut at the chest (Y, LH-98): only in 3D.
    CommandAction {
        id: actWallCut
        cmd: "view.wallCut"
        group: "view"
        text: free.texts.t("view.wallCut")
        shortcut: "Y"
        keys: "Y"
        checkable: true
        enabled: free.controller.loaded && !free.locked && free.controller.viewFree === true
        onToggled: free.controller.freeLook("cut")
    }
    // Look through the selected shot's camera (LH-99); from the plan it opens the 3D view and
    // ending the look returns. No key: Z, the one letter left, means nothing here.
    CommandAction {
        id: actThrough
        cmd: "view.through"
        group: "view"
        text: free.texts.t("view.through")
        checkable: true
        enabled: free.controller.loaded && !free.locked
        // The entry shows what is true: a look that was refused leaves it unchecked.
        onToggled: actThrough.checked = free.controller.freeLook("camera").split(" ").includes("camera")
    }
    Binding {
        target: actWallCut
        property: "checked"
        value: free.look.split(" ").includes("cut")
    }
    Binding {
        target: actThrough
        property: "checked"
        value: free.look.split(" ").includes("camera")
    }
    // The checkmark follows the controller, which also leaves 3D when another project opens.
    Binding {
        target: actFree
        property: "checked"
        value: free.controller.viewFree === true
    }
}
