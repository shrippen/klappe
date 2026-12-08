import QtQuick
import io.github.shrippen.klappe
import "lib"
import "../../qml"

// The two cards over the text (search, format check): only one is open at a time, the one
// opened last wins, and the open one goes to the other edge for a hit under it.
Item {
    id: root

    Watchdog {}
    Controller { id: ctl }
    Texts { id: texts; source: ctl.texts }
    ScreenplayView {
        id: view
        width: 1200
        height: 800
        texts: texts
        controller: ctl
        debounceMs: 50
    }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function cardY(card) {
        return card.mapToItem(view, 0, 0).y
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const example = Qt.resolvedUrl("../../../../testdata/beispiel.klappe")
            if (!ctl.openProject(example)) {
                return root.fail("project did not open")
            }
            const words = []
            for (let i = 0; i < 30; i++) {
                words.push("wort" + i)
            }
            ctl.editScript("INT. SAAL - TAG\n\n" + words.join(" ") + " \n\nEs regnet.\n")
            const search = view.search
            const lint = view.lint

            search.open()
            if (!search.visible || lint.visible) {
                return root.fail("search open: " + search.visible + " " + lint.visible)
            }
            lint.open()
            if (search.visible || !lint.visible) {
                return root.fail("the lint card takes over: " + search.visible + " " + lint.visible)
            }
            search.open()
            if (!search.visible || lint.visible) {
                return root.fail("the search card takes over: " + search.visible + " " + lint.visible)
            }
            search.close()
            if (search.visible || lint.visible) {
                return root.fail("both closed")
            }

            // The open card goes to the bottom for a hit under it.
            lint.open()
            view.showText(30, 115)
            if (root.cardY(lint) < view.height / 2) {
                return root.fail("lint card stays over a wrapped hit: " + root.cardY(lint))
            }
            // The card that opens next takes the place the last one stood at.
            search.open()
            if (root.cardY(search) < view.height / 2) {
                return root.fail("search card at the place of the lint card: " + root.cardY(search))
            }
            Qt.exit(0)
        }
    }
}
