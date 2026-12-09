import QtQuick
import QtTest
import "../../qml"

// ExportDialog (LH-80, LH-81): what it sends the controller, that it starts from the project's
// paper and that the folder is the controller's to offer. The file dialog is the platform's; the tests hand it the chosen file with `save`.
TestCase {
    id: tc
    name: "ExportDialog"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property var calls: []

        function call(name, args) {
            calls.push([name].concat(args))
            return true
        }
        function clearStatus() {}
        function exportFile(extension) { return "file:///work/Wartburg-Plan-A." + extension }
        function exportTo(kind, order, paper, path) { return call("exportTo", [kind, order, paper, path]) }
        // The characters of the dialogue report (services `DialogueFigure`).
        property var figures: [{ id: "anna", name: "ANNA", replies: 3 }, { id: "bob", name: "BOB", replies: 2 }]
        function dialogueFigures() { return JSON.stringify(figures) }
        function exportDialogue(figure, format, path) { return call("exportDialogue", [figure, format, path]) }
        function reportFile(report) { return "file:///work/" + report + ".pdf" }
        // What the video's range reads (LH-84): the plan's length, the selected shot and the
        // shot list (services `ShotRow`).
        property real duration: 20
        property string selectedShot: ""
        property string shotsJson: JSON.stringify([{ id: "s1", number: "12.1", from_s: 0, to_s: 6 },
                                                   { id: "s3", number: "12.3", from_s: 6, to_s: 9.5 }])
        function exportVideo(fps, size, range, shot, fromS, toS, path) {
            return call("exportVideo", [fps, size, range, shot, fromS, toS, path])
        }
    }

    TestTexts { id: de; language: "de" }

    Component {
        id: dialogComponent
        ExportDialog {
            texts: de
            controller: fake
            papers: [{ id: "a4", label: "A4" }, { id: "a3", label: "A3" }, { id: "letter", label: "Letter" }]
            orientations: ["portrait", "landscape"]
            reportFormats: ["pdf", "csv", "ods", "xlsx"]
            // The project view's `VideoChoices`.
            video: ({ rates: [24, 25, 30, 50, 60], ranges: ["whole", "shot", "span"],
                      sizes: [{ id: "720p", label: "1280 × 720" }, { id: "1080p", label: "1920 × 1080" },
                              { id: "2160p", label: "3840 × 2160" }],
                      fps: 25, size: "1080p", range: "whole" })
            formats: [
                { id: "pdf", paper: true, extension: "pdf" },
                { id: "png", paper: true, extension: "png" },
                { id: "svg", paper: true, extension: "svg" },
                { id: "csv", paper: false, extension: "csv" },
                { id: "ods", paper: false, extension: "ods" },
                { id: "xlsx", paper: false, extension: "xlsx" },
                { id: "frames", paper: true, extension: null },
                { id: "view3d", paper: false, extension: "png" },
                { id: "camera", paper: false, extension: "png" },
                { id: "mp4", paper: false, extension: "mp4", video: true }
            ]
        }
    }

    function init() {
        fake.calls = []
        fake.selectedShot = ""
        fake.duration = 20
        fake.figures = [{ id: "anna", name: "ANNA", replies: 3 }, { id: "bob", name: "BOB", replies: 2 }]
    }

    // The window hands the selected shot's row down; the fake keeps the id for the controller.
    function select(dialog, id) {
        fake.selectedShot = id
        dialog.shot = JSON.parse(fake.shotsJson).find(s => s.id === id) || null
    }

    function make() {
        const dialog = createTemporaryObject(dialogComponent, tc)
        verify(dialog)
        return dialog
    }

    // Types `text` key by key into the item that has the focus.
    function typeKeys(text) {
        for (const c of text) {
            keyClick(c)
        }
    }

    // D-62: typing narrows the characters of the dialogue report. The name sorts before
    // `test_the_shot_list_asks_for_the_file_only`, whose native file dialog takes the window's focus.
    function test_a_typed_text_narrows_the_characters_and_a_pick_is_the_report_figure() {
        const dialog = make()
        const box = findChild(dialog.contentItem, "figureBox")

        dialog.requestReport("dialog")
        tryCompare(dialog, "opened", true)
        // An earlier test's closed dialog can leave the window without a focus item.
        tc.forceActiveFocus()
        box.forceActiveFocus()
        verify(box.activeFocus)
        typeKeys("bo")
        compare(box.matches, [1])
        keyClick(Qt.Key_Return)

        compare(dialog.figure, "bob")
        compare(box.currentIndex, 1)
    }

    function test_a_plan_export_asks_for_the_paper_first() {
        const dialog = make()

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)
        compare(findChild(dialog.contentItem, "paper").currentIndex, 0)
        compare(findChild(dialog.contentItem, "orientation").currentIndex, 1)
        compare(fake.calls, [])
    }

    // What prints on a sheet asks for it, the video for its own choices; the lists and the
    // views of the plan ask for the file only.
    function test_only_the_formats_that_print_on_paper_ask_for_it() {
        const asks = { pdf: true, png: true, svg: true, frames: true,
                       csv: false, ods: false, xlsx: false, view3d: false, camera: false, mp4: false }

        for (const kind in asks) {
            const dialog = make()
            const files = findChild(dialog, "files")
            const folders = findChild(dialog, "folders")

            dialog.request(kind)

            compare(findChild(dialog.contentItem, "paper").visible, asks[kind], kind)
            compare(dialog.opened || dialog.visible, asks[kind] || kind === "mp4", kind)
            compare(files.visible || folders.visible, !asks[kind] && kind !== "mp4", kind)
            files.close()
            folders.close()
            dialog.close()
        }
    }

    // A format without extension is a folder.
    function test_the_frames_ask_for_a_folder() {
        const dialog = make()
        const folders = findChild(dialog, "folders")

        dialog.request("frames")
        tryCompare(dialog, "opened", true)
        dialog.pick()

        tryCompare(folders, "visible", true)
        folders.close()
        dialog.close()
    }

    function test_it_starts_from_the_projects_paper() {
        const dialog = make()
        dialog.projectSize = "letter"
        dialog.projectOrientation = "portrait"

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)

        compare(findChild(dialog.contentItem, "paper").currentIndex, 2)
        compare(findChild(dialog.contentItem, "orientation").currentIndex, 0)
        compare(dialog.paper, "letter-portrait")
    }

    function test_the_choices_are_named_in_the_language() {
        const dialog = make()
        dialog.request("pdf")
        tryCompare(dialog, "opened", true)

        compare(findChild(dialog.contentItem, "paper").model, ["A4", "A3", "Letter"])
        compare(findChild(dialog.contentItem, "orientation").model, ["Hoch", "Quer"])
    }

    function test_the_shot_list_asks_for_the_file_only() {
        const dialog = make()

        dialog.request("csv")

        verify(!dialog.opened)
        compare(dialog.kind, "csv")
    }

    // The shot list opens the file dialog straight from the menu, with the paper form closed:
    // the dialog still needs the window to show in (QA Q1-01: nothing came).
    function test_the_file_dialog_of_the_shot_list_has_the_window() {
        const dialog = make()
        const files = findChild(dialog, "files")

        dialog.request("csv")

        verify(files.parentWindow !== null)
        compare(files.parentWindow, tc.Window.window)
        files.close()
    }

    // The file dialog adds the suffix itself, before it asks about replacing a file.
    function test_the_file_dialog_carries_the_suffix_of_the_format() {
        const dialog = make()
        const files = findChild(dialog, "files")
        const suffixes = { pdf: "pdf", png: "png", svg: "svg", csv: "csv", ods: "ods", xlsx: "xlsx",
                           view3d: "png", camera: "png" }

        for (const kind in suffixes) {
            dialog.request(kind)
            dialog.pick()
            compare(files.defaultSuffix, suffixes[kind], kind)
            files.close()
            dialog.close()
        }
    }

    function test_the_paper_goes_to_the_plan_exports() {
        const dialog = make()

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "paper").select(1)
        findChild(dialog.contentItem, "orientation").select(0)
        dialog.save("file:///work/a.pdf")
        dialog.kind = "png"
        dialog.save("file:///work/a.png")
        dialog.kind = "svg"
        dialog.save("file:///work/a.svg")

        compare(fake.calls, [["exportTo", "pdf", "cut", "a3-portrait", "file:///work/a.pdf"],
                             ["exportTo", "png", "cut", "a3-portrait", "file:///work/a.png"],
                             ["exportTo", "svg", "cut", "a3-portrait", "file:///work/a.svg"]])
    }

    function test_the_shot_list_follows_the_order() {
        const dialog = make()
        dialog.order = "shooting"
        dialog.kind = "csv"

        dialog.save("file:///work/shots.csv")

        compare(fake.calls, [["exportTo", "csv", "shooting", "a4-landscape", "file:///work/shots.csv"]])
    }

    // The folder of the last output is the controller's to offer, not the dialog's.
    function test_the_suggestion_is_the_controllers() {
        const dialog = make()
        dialog.kind = "pdf"
        compare(dialog.suggestion(), "file:///work/Wartburg-Plan-A.pdf")

        dialog.save("file:///elsewhere/out.pdf")

        compare(dialog.suggestion(), "file:///work/Wartburg-Plan-A.pdf")
    }

    function test_cancelling_the_paper_writes_nothing() {
        const dialog = make()

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)
        dialog.reject()
        tryCompare(dialog, "opened", false)

        compare(fake.calls, [])
    }

    // DB-52: the dialogue report asks for the character first, without the paper form, then
    // for the file.
    function test_the_dialogue_report_asks_for_the_character_first() {
        const dialog = make()
        const box = findChild(dialog.contentItem, "figureBox")

        dialog.requestReport("dialog")
        tryCompare(dialog, "opened", true)
        verify(box.visible)
        verify(!findChild(dialog.contentItem, "paper").visible)
        compare(dialog.figure, "anna")
        compare(box.model, ["ANNA (3)", "BOB (2)"])
        compare(fake.calls, [])

        box.activated(1)
        compare(dialog.figure, "bob")
        dialog.save("file:///work/Dialog.CSV")

        compare(fake.calls, [["exportDialogue", "bob", "csv", "file:///work/Dialog.CSV"]])
    }

    function test_a_plan_export_shows_the_paper_not_the_character() {
        const dialog = make()

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)

        verify(findChild(dialog.contentItem, "paper").visible)
        verify(!findChild(dialog.contentItem, "figureBox").visible)
    }

    // A book without a reply has nobody to choose: nothing opens, the controller says why.
    function test_the_dialogue_report_without_a_reply_opens_nothing() {
        const dialog = make()
        fake.figures = []

        dialog.requestReport("dialog")

        verify(!dialog.opened)
        verify(!findChild(dialog, "files").visible)
    }

    // Choosing a paper and cancelling: the next opening shows the project's again.
    function test_the_display_follows_the_projects_paper_after_a_choice() {
        const dialog = make()
        dialog.projectSize = "a4"
        dialog.projectOrientation = "landscape"
        dialog.request("pdf")
        tryCompare(dialog, "opened", true)
        const paper = findChild(dialog.contentItem, "paper")
        const orientation = findChild(dialog.contentItem, "orientation")

        paper.select(2)
        orientation.select(0)
        compare(dialog.size, "letter")
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.request("pdf")
        tryCompare(dialog, "opened", true)
        compare(dialog.size, "a4")
        compare(paper.currentIndex, 0)
        compare(orientation.currentIndex, 1)
    }

    // LH-84: the video asks for rate, size and range, not for paper; the defaults are the
    // video as it was (25 fps, Full HD, the whole plan).
    function test_the_video_asks_for_rate_size_and_range() {
        const dialog = make()

        dialog.request("mp4")
        tryCompare(dialog, "opened", true)

        compare(dialog.title, "Video ausgeben")
        verify(!findChild(dialog.contentItem, "paper").visible)
        verify(!findChild(dialog.contentItem, "orientation").visible)
        compare(findChild(dialog.contentItem, "fps").model, ["24", "25", "30", "50", "60"])
        compare(findChild(dialog.contentItem, "fps").currentIndex, 1)
        compare(findChild(dialog.contentItem, "videoSize").currentIndex, 1)
        compare(findChild(dialog.contentItem, "range").model, ["Ganzer Plan", "Gewählter Shot", "Von–bis"])
        compare(findChild(dialog.contentItem, "range").currentIndex, 0)
        verify(dialog.acceptEnabled)
        compare(fake.calls, [])

        dialog.save("file:///work/Plan.mp4")

        compare(fake.calls, [["exportVideo", 25, "1080p", "whole", "", 0, 20, "file:///work/Plan.mp4"]])
    }

    function test_the_chosen_rate_size_and_span_go_to_the_controller() {
        const dialog = make()
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)

        findChild(dialog.contentItem, "fps").select(4)
        findChild(dialog.contentItem, "videoSize").select(0)
        findChild(dialog.contentItem, "range").select(2)
        const from = findChild(dialog.contentItem, "fromField")
        const to = findChild(dialog.contentItem, "toField")
        verify(from.visible && to.visible)
        compare(to.displayText, "20")
        from.value = 25
        from.valueModified()
        to.value = 80
        to.valueModified()
        compare(from.displayText, "2,5")
        dialog.save("file:///work/Plan.mp4")

        compare(fake.calls, [["exportVideo", 60, "720p", "span", "", 2.5, 8, "file:///work/Plan.mp4"]])
    }

    // A stretch that ends before it starts cannot go on.
    function test_an_empty_span_cannot_go_on() {
        const dialog = make()
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "range").select(2)
        const from = findChild(dialog.contentItem, "fromField")

        from.value = 200
        from.valueModified()

        verify(!dialog.rangeReady)
        verify(!dialog.acceptEnabled)
        verify(from.invalid)
    }

    // Without a selected shot the shot cannot be chosen, and its hint says why; with one, the
    // dialog names it and its times, and sends its id.
    function test_the_selected_shot_gives_the_range() {
        const dialog = make()
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)
        const range = findChild(dialog.contentItem, "range")
        compare(range.disabledIndexes, [1])
        compare(range.tooltips[1], de.t("export.range.noShot"))
        dialog.close()
        tryCompare(dialog, "opened", false)

        select(dialog, "s3")
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)
        compare(range.disabledIndexes, [])
        range.select(1)
        const times = findChild(dialog.contentItem, "shotTimes")
        verify(times.visible)
        compare(times.text, "Shot 12.3: 6–9,5 s")
        dialog.save("file:///work/Shot.mp4")

        compare(fake.calls, [["exportVideo", 25, "1080p", "shot", "s3", 0, 20, "file:///work/Shot.mp4"]])
    }

    // The choices stay for the session; a shot no longer selected falls back to the whole plan.
    function test_the_choices_stay_and_a_gone_shot_falls_back() {
        const dialog = make()
        select(dialog, "s1")
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "fps").select(0)
        findChild(dialog.contentItem, "range").select(1)
        dialog.close()
        tryCompare(dialog, "opened", false)

        select(dialog, "")
        dialog.request("mp4")
        tryCompare(dialog, "opened", true)

        compare(dialog.fps, 24)
        compare(dialog.range, "whole")
        compare(findChild(dialog.contentItem, "range").currentIndex, 0)
    }

    // D-78: the report view takes the dialogue's character and no file; the choice is the signal.
    function test_the_report_view_asks_for_the_character_only() {
        const dialog = make()
        const picked = []
        dialog.figurePicked.connect(id => picked.push(id))

        dialog.requestFigure()
        tryCompare(dialog, "opened", true)
        findChild(dialog.contentItem, "figureBox").activated(1)
        dialog.accept()

        tryCompare(dialog, "opened", false)
        compare(picked, ["bob"])
        compare(fake.calls, [])
        verify(!findChild(dialog, "files").visible)
    }

    // The report view knows the character already: the file is asked for at once.
    function test_the_report_view_skips_a_known_character() {
        const dialog = make()

        dialog.requestReport("dialog", "bob")
        dialog.save("file:///work/Dialog.ods")

        verify(!dialog.opened)
        compare(fake.calls, [["exportDialogue", "bob", "ods", "file:///work/Dialog.ods"]])
    }

    // Asking for the character alone must not stay on for the menu's dialogue.
    function test_the_report_view_figure_ask_does_not_stay_on() {
        const dialog = make()
        const picked = []
        dialog.figurePicked.connect(id => picked.push(id))
        dialog.requestFigure()
        tryCompare(dialog, "opened", true)
        dialog.close()
        tryCompare(dialog, "opened", false)

        dialog.requestReport("dialog")
        tryCompare(dialog, "opened", true)
        dialog.accept()

        tryCompare(dialog, "opened", false)
        compare(picked, [])
    }

    // Nobody to choose: the report view hears it, the menu's dialogue does not.
    function test_the_report_view_hears_that_nobody_can_be_chosen() {
        const dialog = make()
        const missing = []
        dialog.figureMissing.connect(() => missing.push(true))
        fake.figures = []

        dialog.requestReport("dialog")
        dialog.requestFigure()

        compare(missing, [true])
        verify(!dialog.opened)
    }
}
