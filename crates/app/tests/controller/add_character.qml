import QtQuick
import io.github.shrippen.klappe
import "lib"

// `addCharacter` answers with the id of the new character, empty when refused: the figure tool's
// "New figure ..." selects the figure by it (Q3-06).
Item {
    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            if (!ctl.openProject(Qt.resolvedUrl("../../../../testdata/beispiel.klappe"))) {
                return fail("project did not open")
            }
            const id = ctl.addCharacter("Graf", "G", "red", 0, "")
            const figures = JSON.parse(ctl.choicesJson).figure
            if (typeof id !== "string" || id === "" || !figures.some(f => f.id === id && f.name === "Graf")) {
                return fail("addCharacter did not answer with the new id: " + id + " " + ctl.choicesJson)
            }
            if (ctl.addCharacter("", "", "red", 0, "") !== "") {
                return fail("a refused character must answer empty")
            }
            Qt.exit(0)
        }
    }
}
