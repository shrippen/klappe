import QtQuick
import QtCore
import "lib"

// A form field is sent when it is left. Saving and closing do not take the focus away, so the
// window sends the field with the cursor first: nothing typed is missing in the file or the
// backup. The folder is removed by the test that runs this (qml_tests.rs).
Item {
    id: root

    Watchdog {}

    readonly property url main: "qrc:/qt/qml/io/github/shrippen/klappe/qml/Main.qml"
    property var window: null
    property string roleId: ""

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

    function profile() {
        const controller = find(window.contentItem, "header").controller
        return JSON.parse(controller.projectJson).characters.find(c => c.id === roleId).profile
    }

    function description() {
        return profile().description
    }

    // A save leaves the field as it is: the cursor in it, what was selected still selected.
    function saves(field, key, text) {
        field.forceActiveFocus()
        field.text = text
        field.select(1, 3)
        find(window.contentItem, "header").flushRequested()
        if (profile()[key] !== text) {
            fail("saving leaves " + key + " out: " + profile()[key])
            return false
        }
        if (!field.activeFocus || field.selectedText !== text.slice(1, 3)) {
            fail("saving changed the field " + key + ": '" + field.selectedText + "'")
            return false
        }
        return true
    }

    Component.onCompleted: {
        const component = Qt.createComponent(main)
        window = component.status === Component.Ready ? component.createObject(null) : null
        if (!window) {
            return fail("Main.qml is not made: " + component.errorString())
        }
        const header = find(window.contentItem, "header")
        const ctl = header.controller
        const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
        if (!ctl.createProject(base + "/typed-fields-test", "Getippt")) {
            return fail("project did not open: " + ctl.status)
        }
        roleId = ctl.addCharacter("Anna", "A", "red", 0, "")
        header.moduleRequested("casting")
        find(window.contentItem, "role." + roleId).clicked()
        find(window.contentItem, "roleTabs").currentIndex = 0
        window.requestActivate()
        typing.start()
    }

    Timer {
        id: typing
        interval: 50
        repeat: true
        onTriggered: {
            const form = root.find(root.window.contentItem, "profileForm")
            const area = root.find(form, "descriptionField").area
            area.forceActiveFocus()
            if (!area.activeFocus) {
                return
            }
            stop()

            if (!root.saves(root.find(form, "summaryField"), "summary", "Ein Satz.")
                    || !root.saves(area, "description", "Vor dem Speichern.")) {
                return
            }

            area.text = "Vor dem Schließen."
            root.window.close()
            if (root.description() !== "Vor dem Schließen.") {
                return root.fail("closing leaves the typed field out: " + root.description())
            }
            Qt.exit(0)
        }
    }
}
