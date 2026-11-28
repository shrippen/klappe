import QtQuick
import io.github.shrippen.klappe
import "lib"

// D-48: the working mode decides how the plan draws the view cones and beams: filled while
// resolving, a path around them otherwise, and the project's next opening keeps the mode. Names
// and measures lie on plates.
Item {
    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function shapes() {
        return JSON.parse(ctl.planJson).shapes
    }

    // The cones of one colour: what the mode draws filled (a tint) and what as a path.
    function cones(label) {
        const all = shapes().filter(s => s.label === label)
        return {
            filled: all.filter(s => s.kind === "polygon" && s.fill === "tint").length,
            paths: all.filter(s => s.kind === "polyline" && s.fill === "none" && s.points.length > 6).length
        }
    }

    // The plates behind names and measures: ground-coloured, solid, taken by no click.
    function plates() {
        return shapes().filter(s => s.kind === "polygon" && s.label === "ground" && s.fill === "solid" && s.key === "" && s.selected === false && s.text === "")
    }

    // The captions with a measure: the heights of objects and, in the build mode, the wall lengths.
    function lengths() {
        return shapes().filter(s => s.label === "muted" && s.kind === "circle" && s.key === "" && / m$/.test(s.text))
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            ctl.setMode("resolve")
            if (!ctl.openProject(Qt.resolvedUrl("../../../../testdata/beispiel.klappe"))) {
                return fail("project did not open")
            }

            // The mode set before the project opened is the project's.
            for (const label of ["yellow", "orange"]) {
                if (cones(label).filled === 0) {
                    return fail("resolving: no filled " + label + " cone")
                }
            }

            const heights = lengths().length

            for (const mode of ["build", "stage", "draw"]) {
                ctl.setMode(mode)
                if ((lengths().length > heights) !== (mode === "build")) {
                    return fail(mode + ": measures " + lengths().length + " against " + heights)
                }
                for (const label of ["yellow", "orange"]) {
                    const found = cones(label)
                    if (found.filled !== 0 || found.paths === 0) {
                        return fail(mode + ": " + label + " cones " + JSON.stringify(found))
                    }
                }
            }

            if (plates().length === 0) {
                return fail("the names and measures have no plates")
            }

            ctl.setMode("nonsense")
            if (cones("yellow").filled !== 0) {
                return fail("an unknown mode changed the plan")
            }
            ctl.setMode("resolve")
            if (cones("yellow").filled === 0 || cones("yellow").paths !== 0) {
                return fail("back in resolve the cones are not filled again")
            }

            Qt.exit(0)
        }
    }
}
