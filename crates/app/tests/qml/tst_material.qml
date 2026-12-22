import QtQuick
import QtTest
import QtQuick.Controls as QQC2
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
        property string materialCopying: ""
        property string copyJson: ""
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
        property string sortJson: ""
        function clearStatus() {}
        function materialSortPreview(s, folders, proxies) {
            call("materialSortPreview", [s, folders, proxies])
            return sortJson
        }
        function materialSort(s, folders, proxies, shown) { return call("materialSort", [s, folders, proxies, shown]) }
        function materialCopyPreview(s, folders, proxies, target) {
            call("materialCopyPreview", [s, folders, proxies, target])
            return copyJson
        }
        function materialCopy(s, folders, proxies, shown, target) {
            return call("materialCopy", [s, folders, proxies, shown, target])
        }
        function materialCopyCancel() { call("materialCopyCancel", []) }
        function materialSortUndo(s, shown) { return call("materialSortUndo", [s, shown]) }
        function materialDropRun(device) { return call("materialDropRun", [device]) }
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
        fake.sortJson = sorting()
        fake.materialCopying = ""
        fake.copyJson = sorting({ moves: 0, files: 7, refusal: "" })
    }

    // What the services say about sorting: one file moves, one recording stays.
    function sorting(extra) {
        return JSON.stringify(Object.assign({
            template: "{tag}/{rolle}/{datei}", proxyFolder: true,
            templates: [
                { label: "Tag und Rolle", template: "{tag}/{rolle}/{datei}" },
                { label: "Szene und Shot", template: "Szene {szene}/{shot}/{datei}" }
            ],
            fault: "",
            lines: [
                { from: "A/C0001.NEV", to: "DT01/Hauptshot/C0001.NEV", why: "" },
                { from: "A/C0002.NEV", to: "", why: "bleibt liegen, es fehlt: Rolle" }
            ],
            moves: 1, plan: "p1", summary: "1 Datei(en) ziehen um", notice: "", runs: [], files: 0, refusal: ""
        }, extra || {}))
    }

    // The dialog, opened from the button of the source in view.
    function sortDialog(v) {
        findChild(v, "sort").clicked()
        const dialog = findChild(v, "sortDialog")
        tryCompare(dialog, "opened", true)
        return dialog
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

    function test_sorting_opens_with_the_projects_template() {
        const v = view()
        const dialog = sortDialog(v)

        compare(fake.calls[fake.calls.length - 1], ["materialSortPreview", "src1", "", false])
        compare(dialog.title, "Einsortieren: Karte A")
        compare(findChild(dialog, "sortFolders").text, "{tag}/{rolle}/{datei}")
        verify(findChild(dialog, "sortProxies").checked)
        tryCompare(findChild(dialog, "sortPresets"), "currentIndex", 0)
        compare(findChild(dialog, "sortLines").count, 2)
        verify(!findChild(dialog, "sortNotice").visible)
    }

    function test_sorting_moves_what_was_shown() {
        const v = view()
        const dialog = sortDialog(v)

        dialog.standardButton(QQC2.Dialog.Ok).clicked()

        compare(fake.calls[fake.calls.length - 1], ["materialSort", "src1", "{tag}/{rolle}/{datei}", true, "p1"])
    }

    function test_copying_needs_a_folder_and_asks_for_its_preview() {
        const v = view()
        const dialog = sortDialog(v)

        findChild(dialog, "sortWhere").select(1)

        const accept = dialog.standardButton(QQC2.Dialog.Ok)
        compare(accept.text, "Kopieren")
        verify(!accept.enabled)
        verify(findChild(dialog, "sortChooseTarget").visible)

        dialog.target = "file:///media/disk/Dreh%201"
        dialog.refresh()

        compare(findChild(dialog, "sortTarget").text, "/media/disk/Dreh 1")
        compare(fake.calls[fake.calls.length - 1], ["materialCopyPreview", "src1", "{tag}/{rolle}/{datei}", true, "file:///media/disk/Dreh%201"])
        // Nothing moves by the template, the files are copied all the same.
        tryCompare(accept, "enabled", true)
        accept.clicked()
        compare(fake.calls[fake.calls.length - 1], ["materialCopy", "src1", "{tag}/{rolle}/{datei}", true, "p1", "file:///media/disk/Dreh%201"])
    }

    function test_a_target_that_does_not_do_is_said() {
        fake.copyJson = sorting({ files: 0, refusal: "Ziel und Quelle dürfen nicht ineinander liegen." })
        const v = view()
        const dialog = sortDialog(v)
        findChild(dialog, "sortWhere").select(1)
        dialog.target = "file:///media/card"
        dialog.refresh()

        const refusal = findChild(dialog, "sortRefusal")
        verify(refusal.visible)
        compare(refusal.text, "Ziel und Quelle dürfen nicht ineinander liegen.")
        verify(!dialog.standardButton(QQC2.Dialog.Ok).enabled)
    }

    function test_a_running_copy_shows_how_far_and_can_be_cancelled() {
        const v = view()
        verify(!findChild(v, "materialCopying").visible)

        fake.materialCopying = "Kopiert und geprüft: 1 von 3 Dateien"
        waitForRendering(v)

        const callout = findChild(v, "materialCopying")
        verify(callout.visible)
        compare(callout.text, "Kopiert und geprüft: 1 von 3 Dateien")
        const button = findChild(v, "materialCopyCancel")
        mouseClick(button, button.width / 2, button.height / 2)
        compare(fake.calls[fake.calls.length - 1], ["materialCopyCancel"])
    }

    // Until the preview follows the typing, nothing can be moved by the old one.
    function test_typing_a_template_waits_for_its_preview() {
        const v = view()
        const dialog = sortDialog(v)
        const field = findChild(dialog, "sortFolders")
        field.forceActiveFocus()
        fake.sortJson = sorting({ fault: "Diesen Platzhalter gibt es nicht: {x}", lines: [], moves: 0 })

        field.cursorPosition = 0
        keyClick("a")
        verify(!dialog.standardButton(QQC2.Dialog.Ok).enabled)

        tryCompare(findChild(dialog, "sortHint"), "text", "Diesen Platzhalter gibt es nicht: {x}")
        compare(fake.calls[fake.calls.length - 1], ["materialSortPreview", "src1", "a{tag}/{rolle}/{datei}", true])
        verify(!dialog.standardButton(QQC2.Dialog.Ok).enabled)
        tryCompare(findChild(dialog, "sortPresets"), "currentIndex", 2)
    }

    function test_an_empty_template_is_not_the_projects() {
        const v = view()
        const dialog = sortDialog(v)
        const asked = fake.calls.length

        findChild(dialog, "sortFolders").text = " "
        dialog.refresh()

        compare(fake.calls.length, asked)
        verify(!dialog.standardButton(QQC2.Dialog.Ok).enabled)
        // The templates stay on offer.
        compare(findChild(dialog, "sortPresets").count, 3)
    }

    // An offload began to be read in while the dialog was open.
    function test_a_source_busy_by_now_cannot_be_moved() {
        const v = view()
        const dialog = sortDialog(v)
        verify(dialog.standardButton(QQC2.Dialog.Ok).enabled)

        fake.materialBusy = "src2"

        verify(!dialog.standardButton(QQC2.Dialog.Ok).enabled)
    }

    function test_a_template_of_the_list_is_previewed() {
        const v = view()
        const dialog = sortDialog(v)

        findChild(dialog, "sortPresets").activated(1)

        compare(fake.calls[fake.calls.length - 1], ["materialSortPreview", "src1", "Szene {szene}/{shot}/{datei}", true])
    }

    function test_a_silent_run_of_klecks_can_be_dropped() {
        fake.sortJson = sorting({ runs: [
            { device: "aaaaaaaa", text: "Klecks liest", silent: false },
            { device: "bbbbbbbb", text: "Klecks schweigt", silent: true }
        ] })
        const v = view()
        const dialog = sortDialog(v)

        // Rows of a Repeater are found only from an item, not from the popup.
        verify(!findChild(dialog.contentItem, "sortDropRun.aaaaaaaa").visible)
        findChild(dialog.contentItem, "sortDropRun.bbbbbbbb").clicked()

        compare(fake.calls[fake.calls.length - 1], ["materialDropRun", "bbbbbbbb"])
        tryVerify(() => fake.calls[fake.calls.length - 1][0] === "materialSortPreview")
    }

    function test_the_last_sorting_can_be_undone() {
        const v = view()
        verify(!findChild(v, "sortUndo").visible)

        fake.materialJson = fixture({ undo: "Zuletzt einsortiert: 3 Datei(en)", undo_id: "t1" })

        tryCompare(findChild(v, "sortUndo"), "visible", true)
        compare(findChild(v, "sortLast").text, "Zuletzt einsortiert: 3 Datei(en)")
        findChild(v, "sortUndo").clicked()
        compare(fake.calls[fake.calls.length - 1], ["materialSortUndo", "src1", "t1"])
    }

    // While a source is read or sorted, or lies on another machine, nothing is sorted.
    function test_a_busy_source_is_not_sorted() {
        fake.materialBusy = "src1"
        const v = view()

        verify(!findChild(v, "sort").enabled)
        verify(!findChild(v, "sortUndo").enabled)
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
