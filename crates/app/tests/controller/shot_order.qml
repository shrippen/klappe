import QtQuick
import "lib"

// Q3-03: the shot list's order is one state. The panel sets it on the workspace; the menu
// View > Shot list order (the header) shows and sets the same one.
Item {
    Watchdog {}

    readonly property url main: "qrc:/qt/qml/io/github/shrippen/klappe/qml/Main.qml"

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function find(item, name) {
        if (item.objectName === name) {
            return item
        }
        for (const child of item.children) {
            const found = find(child, name)
            if (found) {
                return found
            }
        }
        return null
    }

    Component.onCompleted: {
        const component = Qt.createComponent(main)
        const window = component.status === Component.Ready ? component.createObject(null) : null
        if (!window) {
            return fail("Main.qml is not made: " + component.errorString())
        }
        const header = find(window.contentItem, "header")
        const workspace = find(window.contentItem, "workspace")
        if (!header || !workspace) {
            return fail("header or workspace not found")
        }

        // The state of an earlier run is kept in the settings: start from a known one.
        workspace.shotOrder = "cut"
        if (header.shotOrder !== "cut") {
            return fail("cut: the menu shows " + header.shotOrder)
        }

        // The panel's switch.
        workspace.shotOrder = "shooting"
        if (header.shotOrder !== "shooting") {
            return fail("panel picked shooting: the menu shows " + header.shotOrder)
        }

        // The menu's item.
        header.shotOrderPicked("cut")
        if (workspace.shotOrder !== "cut" || header.shotOrder !== "cut") {
            return fail("menu picked cut: the panel has " + workspace.shotOrder)
        }
        Qt.exit(0)
    }
}
