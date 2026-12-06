import QtQuick
import QtCore
import io.github.shrippen.klappe
import "lib"

// D-68: the material of the window through the controller. A source is added and read on a
// thread of the bridge (`materialBusy` names it meanwhile, nothing else is changed then), its
// recordings come as `materialJson`, and a role, a slate and an assignment are set, with a
// refusal for what the project or the catalogue does not have. The project is a copy of the
// example and the card holds invented files (both made by qml_tests.rs).
Item {
    id: root

    property string source: ""
    property bool reading: false

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    function material() { return JSON.parse(ctl.materialJson) }

    // The recording with a file of this name.
    function recordingOf(name) {
        return material().recordings.find(r => r.files.some(f => f.name === name))
    }

    Connections {
        target: ctl
        function onMaterialBusyChanged() {
            if (root.reading && ctl.materialBusy === "") {
                root.reading = false
                root.checkRead()
            }
        }
    }

    Timer {
        interval: 0
        running: true
        onTriggered: {
            const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
            if (!ctl.openProject(base + "/material-projekt")) {
                return root.fail("project did not open: " + ctl.status)
            }

            ctl.materialShow("")
            if (material().sources.length !== 0 || material().roles.length === 0 || material().scenes.length === 0) {
                return root.fail("an empty project's material: " + ctl.materialJson)
            }

            root.source = ctl.materialAdd(base + "/material-karte")
            if (root.source === "") {
                return root.fail("the source was not added: " + ctl.status)
            }
            if (ctl.materialBusy !== root.source) {
                return root.fail("the source is not being read: " + ctl.materialBusy)
            }
            // The catalogue is being written by the thread: no other change meanwhile.
            if (ctl.materialRole(root.source, "none", "main") || ctl.materialRescan(root.source)) {
                return root.fail("a change while reading must be refused")
            }
            root.reading = true
        }
    }

    function checkRead() {
        const view = material()
        if (view.current !== root.source || view.sources[0].name !== "material-karte") {
            return root.fail("the source is not in view: " + ctl.materialJson)
        }
        if (view.recordings.length !== 2) {
            return root.fail("expected two recordings, got " + view.recordings.length)
        }
        const main = recordingOf("C0001.MP4")
        const sound = recordingOf("012-003_001.WAV")
        if (!main || main.files.length !== 2 || !sound) {
            return root.fail("the files are not grouped: " + ctl.materialJson)
        }
        if (!main.suggestions.some(s => s.key === "role:main")) {
            return root.fail("no suggestion for the folder Main")
        }

        // Suggestions: take one, turn one down.
        if (!ctl.materialAccept(root.source, main.id, "role:main")) {
            return root.fail("accept failed: " + ctl.status)
        }
        if (recordingOf("C0001.MP4").role !== "main" || recordingOf("C0001.MP4").roleName === "") {
            return root.fail("the role is not set: " + ctl.materialJson)
        }
        const slate = sound.suggestions.find(s => s.key.startsWith("slate"))
        if (!slate || !ctl.materialAccept(root.source, sound.id, slate.key)) {
            return root.fail("the slate was not taken: " + ctl.status)
        }
        if (recordingOf("012-003_001.WAV").sceneNumber !== "12" || recordingOf("012-003_001.WAV").take !== 1) {
            return root.fail("the slate did not assign: " + ctl.materialJson)
        }

        // Role and assignment by hand.
        const scene = material().scenes[0]
        if (!ctl.materialRole(root.source, main.id, "reject") || recordingOf("C0001.MP4").role !== "reject") {
            return root.fail("the role was not changed: " + ctl.status)
        }
        if (!ctl.materialAssign(root.source, main.id, scene.id, scene.shots[1].id, "4")) {
            return root.fail("the assignment was refused: " + ctl.status)
        }
        const assigned = recordingOf("C0001.MP4")
        if (assigned.scene !== scene.id || assigned.shot !== scene.shots[1].id || assigned.take !== 4) {
            return root.fail("the assignment is not shown: " + ctl.materialJson)
        }
        if (!material().filters.some(f => f.key === "scene:" + scene.id)) {
            return root.fail("the scene has no filter: " + ctl.materialJson)
        }

        // Refusals: a shot without its scene, a take that is no number, an unknown role, a file
        // that is not missing.
        if (ctl.materialAssign(root.source, main.id, "", scene.shots[0].id, "")) {
            return root.fail("a shot without a scene must be refused")
        }
        if (ctl.materialAssign(root.source, main.id, scene.id, "", "vier")) {
            return root.fail("a take that is no number must be refused")
        }
        if (ctl.materialRole(root.source, main.id, "nonesuch")) {
            return root.fail("an unknown role must be refused")
        }
        if (ctl.materialForget(root.source, "DT1/Main/C0001.MP4")) {
            return root.fail("a file that is there cannot be forgotten")
        }
        if (recordingOf("C0001.MP4").take !== 4) {
            return root.fail("a refused change changed the recording")
        }

        // The material goes with the project.
        if (!ctl.closeProject() || ctl.materialJson !== "") {
            return root.fail("the material stayed after the project closed")
        }
        Qt.exit(0)
    }
}
