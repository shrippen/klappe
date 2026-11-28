import QtQuick
import QtQuick.Window
import io.github.shrippen.klappe
import "lib"
import "../../qml"
import "../../qml/ProjectData.js" as ProjectData

// D-49: the shot area with the real controller. The scene head names the scene and its
// location; the table starts with the picture of each shot (the camera's view, made by the real
// `CameraPicture`), shows the size as a chip and the figures in the camera's frame as chips.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }

    property var panel: null

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // The item called `name` below `item`, looking into lists' content too.
    function find(item, name) {
        if (item.objectName === name) {
            return item
        }
        const kids = Array.from(item.children)
        if (item.contentItem) {
            kids.push(item.contentItem)
        }
        for (const kid of kids) {
            const found = find(kid, name)
            if (found) {
                return found
            }
        }
        return null
    }

    Window {
        id: window
        width: 380
        height: 700
        visible: true
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            if (!ctl.openProject(Qt.resolvedUrl("../../../../testdata/beispiel.klappe"))) {
                return root.fail("project did not open")
            }
            const scene = ProjectData.of(ctl.projectJson).scenes.find(s => s.id === ctl.sceneId)
            const component = Qt.createComponent(Qt.resolvedUrl("../../qml/ShotPanel.qml"))
            if (component.status !== Component.Ready) {
                return root.fail("ShotPanel does not load: " + component.errorString())
            }
            root.panel = component.createObject(window.contentItem,
                { texts: texts, controller: ctl, width: 380, height: 700, view: "table", scene: scene })
            check.start()
        }
    }

    // How many times the check may find a camera view not there yet (a debug build is slow).
    property int tries: 40

    // The first thing that does not hold, or "" when all holds.
    function problem() {
        const panel = root.panel
        const heading = root.find(panel, "sceneHeading")
        if (!heading || !heading.text.includes("SÄNGERSAAL")) {
            return "the scene head does not name the scene: " + (heading && heading.text)
        }
        const place = root.find(panel, "sceneLocation")
        if (!place || !place.visible || place.text === "") {
            return "the scene head has no location"
        }

        const table = root.find(panel, "shotTable")
        // The window of a scenario may not have polished the list yet.
        root.find(table, "shotRows").forceLayout()
        if (table.columns[0].key !== "image") {
            return "the table does not start with the picture"
        }
        const shots = JSON.parse(ctl.shotsJson)
        const size = root.find(table, "chip-size-" + shots[0].id)
        if (!size || !size.visible || size.text !== texts.t("size." + shots[0].size)) {
            return "the size is no chip"
        }
        const withFigures = shots.find(s => s.figures.length > 0)
        const row = root.find(table, "figureChips-" + withFigures.id)
        const chips = row ? Array.from(row.children).filter(c => c.chipColor !== undefined && c.objectName === "" && c.visible) : []
        if (chips.length !== withFigures.figures.length) {
            return "the figures are no chips: " + chips.length + " of " + withFigures.figures.length
        }
        const view = root.find(table, "shotThumbView")
        if (!view || !view.item) {
            return "a shot without a picture shows no camera view"
        }

        return ""
    }

    Timer {
        id: check
        interval: 250
        repeat: true
        onTriggered: {
            const found = root.problem()
            if (found === "") {
                return Qt.exit(0)
            }
            if (--root.tries <= 0) {
                root.fail(found)
            }
        }
    }
}
