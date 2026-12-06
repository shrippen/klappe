import QtQuick
import QtTest
import "../../qml"

// D-68: the material module. The empty state, the sources and the filters, the table, the
// recording chosen (files, role, assignment, suggestions, a missing file), the notice of a
// missing program and the busy state while a source is read.
TestCase {
    id: tc
    name: "Material"
    width: 1200
    height: 800
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property var calls: []
        property string materialJson: ""
        property string materialBusy: ""
        property string materialNotice: ""
        property string offloadWaiting: ""

        function call(name, args) {
            calls.push([name].concat(args))
            return true
        }
        function offloadGiveUp() { call("offloadGiveUp", []) }
        function materialShow(id) { call("materialShow", [id]) }
        function materialAdd(folder) { return call("materialAdd", [folder]) ? "new" : "" }
        function materialRescan(id) { return call("materialRescan", [id]) }
        function materialAccept(s, r, k) { return call("materialAccept", [s, r, k]) }
        function materialReject(s, r, k) { return call("materialReject", [s, r, k]) }
        function materialRole(s, r, role) { return call("materialRole", [s, r, role]) }
        function materialAssign(s, r, scene, shot, take) { return call("materialAssign", [s, r, scene, shot, take]) }
        function materialForget(s, p) { return call("materialForget", [s, p]) }
    }

    TestTexts { id: de; language: "de" }

    function file(name, part, missing) {
        return { path: "DT1/" + name, name: name, part: part, camera: "Nikon Z 9", frameRate: "25 fps",
                 length: "1:05", colourProfile: "N-Log", missing: missing === true }
    }

    function recording(id, name, extra) {
        return Object.assign({
            id: id, name: name, start: "2026-05-01 10:02", day: "2026-05-01", role: null, roleName: "",
            scene: null, sceneNumber: "", shot: null, shotNumber: "", take: null, length: "1:05",
            fileCount: 1, missing: false, witnessOf: null, witness: "",
            files: [file(name, "Original")], suggestions: []
        }, extra || {})
    }

    // Three recordings of one source: one with a suggestion, one with a file gone, one rejected.
    function fixture(extra) {
        const first = recording("r1", "C0001.NEV", {
            suggestions: [{ key: "role:main", text: "Rolle: Hauptshot", reason: "Ordnername „Main“" }]
        })
        const second = recording("r2", "C0002.NEV", {
            start: "2026-05-01 10:09", missing: true, fileCount: 2,
            files: [file("C0002.NEV", "Original", true), file("C0002.MP4", "Proxy")]
        })
        const third = recording("r3", "D0001.MP4", {
            start: "2026-05-02 09:00", day: "2026-05-02", role: "reject", roleName: "Ausschuss"
        })
        return JSON.stringify(Object.assign({
            current: "src1",
            sources: [
                { id: "src1", name: "Karte A", path: "/karten/a", counts: "Aufnahmen: 3" },
                { id: "src2", name: "Karte B", path: null, counts: "Aufnahmen: 0" }
            ],
            filters: [
                { key: "all", group: "all", label: "Alle", count: 3, ids: ["r1", "r2", "r3"] },
                { key: "day:2026-05-01", group: "day", label: "2026-05-01", count: 2, ids: ["r1", "r2"] },
                { key: "day:2026-05-02", group: "day", label: "2026-05-02", count: 1, ids: ["r3"] },
                { key: "unassigned", group: "state", label: "Nicht zugeordnet", count: 2, ids: ["r1", "r2"] },
                { key: "reject", group: "state", label: "Ausschuss", count: 1, ids: ["r3"] },
                { key: "suggestions", group: "state", label: "Vorschläge", count: 1, ids: ["r1"] }
            ],
            recordings: [first, second, third],
            roles: [{ id: "main", label: "Hauptshot" }, { id: "reject", label: "Ausschuss" }],
            scenes: [{ id: "sc12", number: "12", label: "12 INT. SAAL",
                       shots: [{ id: "s12-1", label: "12.1" }, { id: "s12-2", label: "12.2" }] }]
        }, extra || {}))
    }

    Component {
        id: viewComponent
        MaterialView { texts: de; controller: fake; width: 1200; height: 700 }
    }

    function init() {
        fake.calls = []
        fake.materialJson = fixture()
        fake.materialBusy = ""
        fake.materialNotice = ""
        fake.offloadWaiting = ""
    }

    function view() {
        const v = createTemporaryObject(viewComponent, tc)
        verify(v)
        waitForRendering(v)
        return v
    }

    function pick(v, id) {
        const row = findChild(v, "recording." + id)
        verify(row)
        mouseClick(row, row.width / 2, row.height / 2)
        return findChild(v, "materialRecording")
    }

    function test_a_run_that_waits_for_its_drive_can_be_given_up() {
        const v = view()
        verify(!findChild(v, "offloadWaiting").visible)

        fake.offloadWaiting = "Abzug A001 wartet auf /mnt/shuttle"
        waitForRendering(v)
        const callout = findChild(v, "offloadWaiting")
        verify(callout.visible)
        verify(callout.text.startsWith("Abzug A001 wartet auf /mnt/shuttle"))
        verify(callout.text.includes("nicht mehr eingelesen"))
        const button = findChild(v, "offloadGiveUp")
        compare(button.text, "Nicht mehr warten")
        mouseClick(button, button.width / 2, button.height / 2)

        compare(fake.calls[fake.calls.length - 1], ["offloadGiveUp"])
    }

    function test_the_window_asks_for_the_data_when_it_shows() {
        view()

        compare(fake.calls[0], ["materialShow", ""])
    }

    function test_no_source_shows_one_line_and_the_button() {
        fake.materialJson = ""
        const v = view()

        verify(findChild(v, "materialEmpty").visible)
        verify(findChild(v, "addFirstSource").visible)
        verify(!findChild(v, "materialTable").visible)
    }

    function test_a_source_hides_the_empty_state() {
        const v = view()

        verify(!findChild(v, "materialEmpty").visible)
        verify(findChild(v, "materialTable").visible)
    }

    function test_the_sources_say_where_they_are() {
        const v = view()

        compare(findChild(v, "source.src1").subtitle, "Aufnahmen: 3")
        compare(findChild(v, "source.src2").subtitle, "Nicht auf diesem Rechner · Aufnahmen: 0")
        // The source shown (src1) lies on this machine: it can be read again.
        verify(findChild(v, "rescan").enabled)
    }

    function test_read_again_and_a_picked_source_call_the_controller() {
        const v = view()

        findChild(v, "rescan").clicked()
        findChild(v, "source.src2").clicked()

        compare(fake.calls.filter(c => c[0] === "materialRescan"), [["materialRescan", "src1"]])
        compare(fake.calls[fake.calls.length - 1], ["materialShow", "src2"])
    }

    function test_the_table_lists_the_recordings_with_their_marks() {
        const v = view()
        const rows = findChild(v, "recordingRows")

        compare(rows.count, 3)
        verify(findChild(v, "mark.r1").visible)
        compare(findChild(v, "mark.r1").text, "?")
        compare(findChild(v, "mark.r2").text, "!")
        verify(!findChild(v, "mark.r3").visible)
    }

    function test_a_filter_narrows_the_table() {
        const v = view()

        findChild(v, "filter.reject").clicked()

        compare(findChild(v, "recordingRows").count, 1)
        verify(findChild(v, "recording.r3"))
        findChild(v, "filter.suggestions").clicked()
        compare(findChild(v, "recordingRows").count, 1)
        verify(findChild(v, "recording.r1"))
    }

    function test_no_recording_chosen_says_so() {
        const v = view()

        verify(findChild(v, "materialPick").visible)
        verify(!findChild(v, "materialRecording").visible)
    }

    function test_accepting_and_rejecting_a_suggestion_name_the_ids() {
        const v = view()
        pick(v, "r1")

        findChild(v, "accept.role:main").clicked()
        findChild(v, "reject.role:main").clicked()

        compare(fake.calls.filter(c => c[0] === "materialAccept" || c[0] === "materialReject"), [
            ["materialAccept", "src1", "r1", "role:main"],
            ["materialReject", "src1", "r1", "role:main"]
        ])
    }

    function test_a_missing_file_can_be_forgotten() {
        const v = view()
        const pane = pick(v, "r2")

        verify(findChild(pane, "forget.DT1/C0002.NEV").visible)
        verify(!findChild(pane, "forget.DT1/C0002.MP4").visible)
        findChild(pane, "forget.DT1/C0002.NEV").clicked()

        compare(fake.calls[fake.calls.length - 1], ["materialForget", "src1", "DT1/C0002.NEV"])
    }

    function test_the_role_is_chosen_from_the_catalogue() {
        const v = view()
        const pane = pick(v, "r1")
        const box = findChild(pane, "roleBox")

        compare(box.model, ["Keine Rolle", "Hauptshot", "Ausschuss"])
        box.activated(1)

        compare(fake.calls[fake.calls.length - 1], ["materialRole", "src1", "r1", "main"])
    }

    function test_the_assignment_follows_the_scene_with_its_shots() {
        const v = view()
        const pane = pick(v, "r1")
        const scene = findChild(pane, "sceneBox")
        const shot = findChild(pane, "shotBox")

        verify(!shot.enabled)
        scene.activated(1)

        compare(fake.calls[fake.calls.length - 1], ["materialAssign", "src1", "r1", "sc12", "", ""])
    }

    function test_the_shown_assignment_is_the_recordings() {
        fake.materialJson = fixture({
            recordings: [recording("r1", "C0001.NEV", {
                role: "main", roleName: "Hauptshot", scene: "sc12", sceneNumber: "12",
                shot: "s12-2", shotNumber: "12.2", take: 3, witnessOf: "r9", witness: "C0009.NEV"
            })]
        })
        fake.materialJson = JSON.stringify(Object.assign(JSON.parse(fake.materialJson), {
            filters: [{ key: "all", group: "all", label: "Alle", count: 1, ids: ["r1"] }]
        }))
        const v = view()
        const pane = pick(v, "r1")

        tryCompare(findChild(pane, "roleBox"), "currentIndex", 1)
        tryCompare(findChild(pane, "sceneBox"), "currentIndex", 1)
        tryCompare(findChild(pane, "shotBox"), "currentIndex", 2)
        compare(findChild(pane, "takeField").text, "3")
        verify(findChild(pane, "witnessOf").visible)
        compare(findChild(pane, "witnessOf").text, "Witness von: C0009.NEV")
    }

    function test_a_take_goes_with_the_scene_and_shot() {
        fake.materialJson = fixture({
            recordings: [recording("r1", "C0001.NEV", { scene: "sc12", shot: "s12-1" })],
            filters: [{ key: "all", group: "all", label: "Alle", count: 1, ids: ["r1"] }]
        })
        const v = view()
        const pane = pick(v, "r1")
        const take = findChild(pane, "takeField")

        take.text = "4"
        take.editingFinished()

        compare(fake.calls[fake.calls.length - 1], ["materialAssign", "src1", "r1", "sc12", "s12-1", "4"])
    }

    function test_a_missing_program_shows_its_note() {
        fake.materialNotice = "exiftool ist nicht installiert."
        const v = view()

        verify(findChild(v, "materialNotice").visible)
        compare(findChild(v, "materialNotice").text, "exiftool ist nicht installiert.")
    }

    function test_without_a_note_none_shows() {
        const v = view()

        verify(!findChild(v, "materialNotice").visible)
    }

    function test_while_a_source_is_read_nothing_can_be_started_or_changed() {
        fake.materialBusy = "src1"
        const v = view()
        const pane = pick(v, "r1")

        verify(!findChild(v, "rescan").enabled)
        verify(!findChild(v, "addSource").enabled)
        verify(!pane.enabled)
    }
}
