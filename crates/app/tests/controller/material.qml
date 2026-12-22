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
    /// What to check when the files stopped moving.
    property var afterSort: null

    Watchdog {}
    Controller { id: ctl }

    function fail(message) {
        console.error(message)
        Qt.exit(1)
    }

    // An empty folder for a new project, made by no one yet.
    function fresh() {
        return StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test/material-neu"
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
            } else if (root.afterSort && ctl.materialBusy === "") {
                const next = root.afterSort
                root.afterSort = null
                next()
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
            // The thread writes into the project's folder: it stays where it is and open.
            if (ctl.renameFolder("Umbenannt") || ctl.closeProject()
                    || ctl.createProject(root.fresh(), "Neu")) {
                return root.fail("renaming or closing while reading must be refused")
            }
            root.reading = true
        }
    }

    // Reports a failure and tells the caller to stop.
    function failed(text) {
        root.fail(text)
        return false
    }

    function checkRead() {
        const view = material()
        if (view.current !== root.source || view.sources[0].name !== "material-karte") {
            return root.failed("the source is not in view: " + ctl.materialJson)
        }
        if (view.recordings.length !== 2) {
            return root.failed("expected two recordings, got " + view.recordings.length)
        }
        const main = recordingOf("C0001.MP4")
        const sound = recordingOf("012-003_001.WAV")
        if (!main || main.files.length !== 2 || !sound) {
            return root.failed("the files are not grouped: " + ctl.materialJson)
        }
        if (!main.suggestions.some(s => s.key === "role:main")) {
            return root.failed("no suggestion for the folder Main")
        }
        if (checkSuggestions(main, sound) && checkByHand(main) && checkRefusals(main)) {
            checkSorted()
        }
    }

    // Suggestions: take one, turn one down.
    function checkSuggestions(main, sound) {
        if (!ctl.materialAccept(root.source, main.id, "role:main")) {
            return root.failed("accept failed: " + ctl.status)
        }
        if (recordingOf("C0001.MP4").role !== "main" || recordingOf("C0001.MP4").roleName === "") {
            return root.failed("the role is not set: " + ctl.materialJson)
        }
        const slate = sound.suggestions.find(s => s.key.startsWith("slate"))
        if (!slate || !ctl.materialAccept(root.source, sound.id, slate.key)) {
            return root.failed("the slate was not taken: " + ctl.status)
        }
        if (recordingOf("012-003_001.WAV").sceneNumber !== "12" || recordingOf("012-003_001.WAV").take !== 1) {
            return root.failed("the slate did not assign: " + ctl.materialJson)
        }
        return true
    }

    // Role and assignment by hand.
    function checkByHand(main) {
        const scene = material().scenes[0]
        if (!ctl.materialRole(root.source, main.id, "reject") || recordingOf("C0001.MP4").role !== "reject") {
            return root.failed("the role was not changed: " + ctl.status)
        }
        if (!ctl.materialAssign(root.source, main.id, scene.id, scene.shots[1].id, "4")) {
            return root.failed("the assignment was refused: " + ctl.status)
        }
        const assigned = recordingOf("C0001.MP4")
        if (assigned.scene !== scene.id || assigned.shot !== scene.shots[1].id || assigned.take !== 4) {
            return root.failed("the assignment is not shown: " + ctl.materialJson)
        }
        if (!material().filters.some(f => f.key === "scene:" + scene.id)) {
            return root.failed("the scene has no filter: " + ctl.materialJson)
        }
        return true
    }

    // Refusals: a shot without its scene, a take that is no number, an unknown role, a file
    // that is not missing.
    function checkRefusals(main) {
        const scene = material().scenes[0]
        if (ctl.materialAssign(root.source, main.id, "", scene.shots[0].id, "")) {
            return root.failed("a shot without a scene must be refused")
        }
        if (ctl.materialAssign(root.source, main.id, scene.id, "", "vier")) {
            return root.failed("a take that is no number must be refused")
        }
        if (ctl.materialRole(root.source, main.id, "nonesuch")) {
            return root.failed("an unknown role must be refused")
        }
        if (ctl.materialForget(root.source, "DT1/Main/C0001.MP4")) {
            return root.failed("a file that is there cannot be forgotten")
        }
        if (recordingOf("C0001.MP4").take !== 4) {
            return root.failed("a refused change changed the recording")
        }
        return true
    }

    // Sorting moves the files on a thread, the undo takes them back, then the project closes.
    function checkSorted() {
        const folders = "{rolle}/{datei}"
        const preview = JSON.parse(ctl.materialSortPreview(root.source, folders, false))
        if (preview.moves < 1 || ctl.materialSort(root.source, folders, false, "another") !== true) {
            return root.failed("sorting did not start: " + JSON.stringify(preview))
        }
        if (ctl.materialSort(root.source, folders, false, preview.plan) || ctl.materialSortUndo(root.source, material().undo_id)) {
            return root.failed("a second run while the files move must be refused")
        }
        // Another plan than shown: nothing moved.
        root.afterSort = () => {
            if (material().undo !== "" || !ctl.materialSort(root.source, folders, false, preview.plan)) {
                return root.failed("a changed source was sorted: " + ctl.status)
            }
            root.afterSort = () => checkUndone(preview)
        }
        return true
    }

    function checkUndone(preview) {
        const line = preview.lines.find(l => l.to !== "")
        const has = path => material().recordings.some(r => r.files.some(f => f.path === path))
        if (material().undo === "" || !has(line.to) || has(line.from)) {
            return root.failed("the files were not sorted: " + ctl.status)
        }
        // The source's checksum list has lost its chain (qml_tests.rs).
        if (!ctl.materialNotice.includes("chain")) {
            return root.failed("no word of the broken list: " + ctl.materialNotice)
        }
        if (!ctl.materialSortUndo(root.source, material().undo_id)) {
            return root.failed("the undo did not start: " + ctl.status)
        }
        root.afterSort = () => {
            if (material().undo !== "" || !has(line.from)) {
                return root.failed("the files did not come back: " + ctl.status)
            }
            checkCopied(preview)
        }
        return true
    }

    // Copying to another folder (D-80): the copy becomes the source, the undo goes back.
    function checkCopied(sorting) {
        const folders = "{rolle}/{datei}"
        const base = StandardPaths.writableLocation(StandardPaths.TempLocation) + "/klappe-export-test"
        const target = base + "/material-platte"
        const inside = JSON.parse(ctl.materialCopyPreview(root.source, folders, false, base + "/material-karte"))
        if (inside.refusal === "") {
            return root.failed("copying into the source must be refused")
        }
        const preview = JSON.parse(ctl.materialCopyPreview(root.source, folders, false, target))
        if (preview.refusal !== "" || preview.files < 3 || preview.plan !== sorting.plan) {
            return root.failed("the copy preview: " + JSON.stringify(preview))
        }
        if (!ctl.materialCopy(root.source, folders, false, preview.plan, target)) {
            return root.failed("the copy did not start: " + ctl.status)
        }
        if (ctl.materialCopying === "" || ctl.closeProject()) {
            return root.failed("a running copy is shown and keeps the project open")
        }
        const line = preview.lines.find(l => l.to !== "")
        const has = path => material().recordings.some(r => r.files.some(f => f.path === path))
        root.afterSort = () => {
            if (ctl.materialCopying !== "" || !has(line.to) || material().undo === ""
                    || !ctl.materialNotice.includes("material-platte")) {
                return root.failed("the copy is not the source: " + ctl.materialNotice)
            }
            if (!ctl.materialSortUndo(root.source, material().undo_id)) {
                return root.failed("the copy's undo did not start: " + ctl.status)
            }
            root.afterSort = () => {
                if (!has(line.from) || material().undo !== "") {
                    return root.failed("the source did not go back: " + ctl.status)
                }
                checkClosed()
            }
        }
        return true
    }

    // The material goes with the project.
    function checkClosed() {
        if (!ctl.closeProject() || ctl.materialJson !== "") {
            return root.failed("the material stayed after the project closed")
        }
        // The refused one left nothing: the folder takes a new project now.
        if (!ctl.createProject(root.fresh(), "Neu")) {
            return root.failed("a refused new project was written: " + ctl.status)
        }
        Qt.exit(0)
    }
}
