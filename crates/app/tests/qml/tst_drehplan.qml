import QtQuick
import QtTest
import Kante
import "../../qml"

// D-79: the shooting schedule's board: strips with and without a synopsis, the column of the
// scenes on no day in a window that is not wide, the mouse and the keys. The controller only
// records the edits; what they do is `tests/controller/schedule.qml`'s.
TestCase {
    id: tc
    name: "Drehplan"
    width: 1500
    height: 800
    when: windowShown
    visible: true

    TestTexts { id: de; language: "de" }

    // One controller for all: it outlives every view, so none reads it gone.
    ScheduleFake { id: fake }
    Component {
        id: viewComponent
        DrehplanView { texts: de; width: tc.width; height: tc.height }
    }
    Component {
        id: dialogsComponent
        ScheduleDialogs { texts: de; controller: fake }
    }

    function makeView(width) {
        fake.board = fake.example()
        fake.edits = []
        fake.picked = []
        fake.sceneId = ""
        fake.apply = null
        const view = createTemporaryObject(viewComponent, tc, { controller: fake, width: width, tierWidth: width })
        verify(view)
        waitForRendering(view)
        return view
    }

    function strip(view, name) {
        const item = findChild(view, name)
        verify(item, name)
        return item
    }

    function edits() {
        return JSON.stringify(fake.edits)
    }

    // Drags the strip `from` to `dy` off the middle of `to`.
    function drag(view, from, to, dy) {
        const start = strip(view, from)
        const end = typeof to === "string" ? strip(view, to) : to
        const a = start.mapToItem(tc, 40, start.height / 2)
        const b = end.mapToItem(tc, 40, end.height / 2 + dy)
        mouseDrag(tc, a.x, a.y, b.x - a.x, b.y - a.y)
    }

    function test_a_synopsis_is_the_second_line() {
        const view = makeView(1500)
        const two = strip(view, "strip.s1")
        const one = strip(view, "strip.s2")

        compare(findChild(two, "second").text, "Die Wache schläft.")
        verify(findChild(two, "second").visible)
        verify(!findChild(one, "second").visible)
        verify(two.height > one.height, two.height + " " + one.height)
        compare(findChild(one, "setting").text, "INT")
        compare(findChild(one, "time").text, "TAG")
    }

    function test_a_window_that_is_not_wide_folds_the_column() {
        const view = makeView(900)
        const column = findChild(view, "openColumn")
        const grip = findChild(view, "openGrip")

        verify(!column.visible)
        verify(grip.visible)
        mouseClick(grip)
        tryCompare(column, "visible", true)
        verify(findChild(view, "dayRows").width > 0)
        mouseClick(grip)
        tryCompare(column, "visible", false)
    }

    function test_a_wide_window_shows_the_column() {
        const view = makeView(1500)

        verify(findChild(view, "openColumn").visible)
    }

    function test_drag_within_a_day() {
        const view = makeView(1500)

        drag(view, "strip.s2", "strip.s1", -8)

        compare(edits(), JSON.stringify([{ MoveStrip: { schedule: "a", day: "d1", from: 1, to_day: "d1", at: 0 } }]))
    }

    function test_drag_to_another_day() {
        const view = makeView(1500)

        drag(view, "strip.s1", "strip.s3", 8)

        compare(edits(), JSON.stringify([{ MoveStrip: { schedule: "a", day: "d1", from: 0, to_day: "d2", at: 1 } }]))
    }

    function test_drag_onto_a_day_and_off_it() {
        const view = makeView(1500)

        drag(view, "strip.s4", "strip.s3", -8)
        drag(view, "strip.s3", findChild(view, "openColumn"), 0)

        compare(edits(), JSON.stringify([
            { PlaceStrip: { schedule: "a", day: "d2", at: 0, strip: { kind: "scene", scene: "s4" } } },
            { RemoveStrip: { schedule: "a", day: "d2", at: 0 } }]))
    }

    function test_the_keys_move_the_focused_strip() {
        const view = makeView(1500)
        strip(view, "strip.s1").forceActiveFocus()

        keyClick(Qt.Key_Down, Qt.AltModifier)
        keyClick(Qt.Key_Delete)
        strip(view, "strip.s4").forceActiveFocus()
        keyClick(Qt.Key_Left, Qt.AltModifier)

        compare(fake.edits.length, 3, edits())
        compare(fake.edits[0].MoveStrip.at, 1)
        verify(fake.edits[1].RemoveStrip)
        compare(fake.edits[2].PlaceStrip.strip.scene, "s4")
    }

    function test_the_arrows_step_over_the_heads() {
        const view = makeView(1500)
        strip(view, "strip.s2").forceActiveFocus()

        keyClick(Qt.Key_Down)

        verify(strip(view, "strip.s3").activeFocus)
        compare(edits(), "[]")
    }

    function test_a_click_picks_the_scene() {
        const view = makeView(1500)

        mouseClick(strip(view, "strip.s2"))

        compare(fake.picked, ["s2"])
        compare(edits(), "[]")
    }

    // A view on a long plan, with scene `l1-0` dragged to the lower edge of the days and held.
    function holdAtEdge() {
        const view = makeView(1500)
        fake.board = fake.longPlan(10)
        fake.sessionRevision++
        waitForRendering(view)
        const list = findChild(view, "dayRows")
        const start = strip(view, "strip.l1-0")
        const a = start.mapToItem(tc, 40, start.height / 2)
        const b = list.mapToItem(tc, 40, list.height - 8)

        mousePress(tc, a.x, a.y)
        mouseMove(tc, a.x, a.y + 40)
        mouseMove(tc, b.x, b.y)
        return { view: view, list: list, at: b }
    }

    function test_a_drag_holds_while_the_days_scroll() {
        const held = holdAtEdge()

        tryVerify(() => held.list.atYEnd, 30000)
        verify(held.view.dragged, "the drag broke off")
        mouseRelease(tc, held.at.x, held.at.y)

        compare(fake.edits.length, 1, edits())
        compare(fake.edits[0].MoveStrip.day, "d1")
        compare(fake.edits[0].MoveStrip.to_day, "d10")
        compare(held.view.spot, null)
        tryVerify(() => strip(held.view, "strip.l1-0").activeFocus, 1000, "the focus is gone")
    }

    // The button is still down after Escape: neither moving nor letting go does anything.
    function test_escape_ends_a_drag() {
        const view = makeView(1500)
        const from = strip(view, "strip.s2").mapToItem(tc, 40, 5)

        mousePress(tc, from.x, from.y)
        mouseMove(tc, from.x, from.y + 60)
        verify(view.dragged)
        keyClick(Qt.Key_Escape)
        mouseMove(tc, from.x, from.y + 63)

        compare(view.dragged, null)
        mouseRelease(tc, from.x, from.y + 63)
        compare(edits(), "[]")
        compare(fake.picked, [])
    }

    function test_a_drag_broken_off_by_the_scroll_leaves_no_spot() {
        const held = holdAtEdge()
        held.list.contentYChanged.connect(held.view.cancelDrag)

        tryCompare(held.view, "dragged", null)
        wait(100)

        compare(held.view.spot, null)
        mouseRelease(tc, held.at.x, held.at.y)
        compare(edits(), "[]")
    }

    function test_alt_on_a_day_head_moves_the_day() {
        const view = makeView(1500)
        const head = strip(view, "day.d1")
        findChild(head, "dayMenu").forceActiveFocus()

        keyClick(Qt.Key_Down, Qt.AltModifier)
        keyClick(Qt.Key_Up, Qt.AltModifier)

        compare(edits(), JSON.stringify([{ MoveDay: { schedule: "a", day: "d1", at: 1 } }]))
    }

    function test_a_break_sent_to_a_day_keeps_the_focus() {
        const view = makeView(1500)
        const pause = { kind: "break", note: "Mittag" }
        fake.board.shown.days[0].strips = [pause]
        fake.sessionRevision++
        fake.apply = () => {
            const days = fake.board.shown.days
            days[1].strips.push(days[0].strips.pop())
        }

        view.sendTo({ kind: "break", day: "d1", at: 0, scene: "", note: "Mittag" }, 1)

        tryVerify(() => strip(view, "note.d2.1").activeFocus)
    }

    function test_delete_with_a_folded_column_keeps_the_focus() {
        const view = makeView(900)
        fake.apply = () => {
            const shown = fake.board.shown
            shown.unscheduled.push(shown.days[0].strips.shift())
        }
        strip(view, "strip.s1").forceActiveFocus()

        keyClick(Qt.Key_Delete)

        verify(strip(view, "strip.s2").activeFocus)
    }

    // Long enough for a removed row to be destroyed: until then it still says it has the focus.
    readonly property int rowsGone: 100

    // The first day with these strips; a removal takes them out as the edit would.
    function noteView(width, strips) {
        const view = makeView(width)
        fake.board.shown.days[0].strips = strips
        fake.sessionRevision++
        waitForRendering(view)
        fake.apply = edit => fake.board.shown.days[0].strips.splice(edit.RemoveStrip.at, 1)
        return view
    }

    function note(kind, text) {
        return { kind: kind, note: text }
    }

    function test_delete_of_a_note_focuses_the_next_strip() {
        const view = noteView(1500, [note("break", "a"), note("move", "b")])
        strip(view, "note.d1.0").forceActiveFocus()

        keyClick(Qt.Key_Delete)
        wait(rowsGone)

        tryVerify(() => strip(view, "note.d1.0").activeFocus, 1000, "the focus is gone")
    }

    function test_delete_of_the_last_note_focuses_the_one_before() {
        const view = noteView(1500, [fake.scene("s1", "1", ""), note("break", "a")])
        strip(view, "note.d1.1").forceActiveFocus()

        keyClick(Qt.Key_Delete)
        wait(rowsGone)

        tryVerify(() => strip(view, "strip.s1").activeFocus, 1000, "the focus is gone")
    }

    function test_delete_of_the_only_strip_focuses_the_day() {
        const view = noteView(1500, [note("break", "a")])
        strip(view, "note.d1.0").forceActiveFocus()

        keyClick(Qt.Key_Delete)
        wait(rowsGone)

        tryVerify(() => strip(view, "day.d1").activeFocus, 1000, "the focus is gone")
    }

    function test_the_menu_removes_a_note_and_keeps_the_focus() {
        const view = noteView(1500, [note("break", "a"), fake.scene("s1", "1", "")])
        const row = strip(view, "note.d1.0")
        row.forceActiveFocus()
        keyClick(Qt.Key_Menu)
        const item = findChild(view, "unschedule")
        tryVerify(() => item.visible && item.height > 0)
        waitForRendering(view)

        mouseClick(item)
        wait(rowsGone)

        compare(fake.edits.length, 1, edits())
        tryVerify(() => strip(view, "strip.s1").activeFocus, 1000, "the focus is gone")
    }

    function test_a_day_head_prints_its_sums() {
        const view = makeView(1500)

        const text = findChild(strip(view, "day.d1"), "summary").text

        verify(text.includes("Seiten: 1 3/8 · Vorstopp 4:10 · Drehzeit 9:00"), text)
    }

    // N-25: the head names the extras of the day only when there are any.
    function test_a_day_head_counts_the_extras() {
        const view = makeView(1500)
        const board = fake.example()
        board.shown.days[0].extras = 12
        board.shown.days[0].free = "1:00"
        board.shown.days[1].extras = 0
        fake.board = board
        fake.sessionRevision++
        waitForRendering(view)

        const first = findChild(strip(view, "day.d1"), "summary").text
        const second = findChild(strip(view, "day.d2"), "summary").text

        verify(first.includes("Komparsen 12"), first)
        verify(/Drehzeit [0-9:]+ · davon freie Zeilen 1:00 · /.test(first), first)
        verify(!second.includes("Komparsen"), second)
    }

    function test_no_plan_offers_one() {
        failOnWarning(/TypeError/)
        const view = makeView(1500)
        fake.board = { versions: [], shown: null }
        fake.sessionRevision++

        verify(findChild(view, "noSchedule").visible)
        mouseClick(findChild(view, "addSchedule"))

        compare(fake.edits[0].AddSchedule.name, "Fassung 1")
        compare(view.versionId, fake.board.shown.id)
        verify(view.versionId !== "")
    }

    // 31 February: the field keeps the old date, so the day must not be sent with it.
    function test_an_unreadable_date_keeps_the_dialog() {
        const dialogs = createTemporaryObject(dialogsComponent, tc)
        const sent = []
        dialogs.askDay({ date: "2027-03-15", unit: 1 }, (date, unit) => {
            sent.push(date)
            return true
        })
        const form = findChild(dialogs, "dayDialog")
        tryCompare(form, "opened", true)
        const field = findChild(form, "dateField")
        field.forceActiveFocus()
        keyClick(Qt.Key_A, Qt.ControlModifier)
        for (const letter of "31.02.2027") {
            keyClick(letter)
        }
        form.accept()

        compare(sent, [])
        tryCompare(form, "opened", true)
        verify(findChild(form, "error").visible)
    }

    // N-51: red, a sign and a word; the reason in the tip and for a screen reader, the day names
    // who is blocked. A person comes without a title.
    function test_a_blocked_strip_and_day_say_who_and_why() {
        const view = makeView(1500)
        const rows = [{ kind: "location", name: "Villa", title: "Führung", start: "10:00", end: "12:00" },
                      { kind: "person", name: "Jo", title: "", start: "", end: "" }]
        const said = "Villa: Führung (10:00–12:00) · Jo: nicht verfügbar"
        const board = fake.example()
        board.shown.days[0].blocked = rows
        board.shown.days[0].strips[0].blocked = rows
        fake.board = board
        fake.sessionRevision++
        waitForRendering(view)

        const blocked = strip(view, "strip.s1")
        const free = strip(view, "strip.s2")
        const mark = findChild(blocked, "blocked")
        verify(mark.visible)
        verify(!findChild(free, "blocked").visible)
        compare(findChild(blocked, "blockedTip").text, said)
        compare(findChild(free, "blockedTip").text, "")
        verify(blocked.Accessible.name.includes(said), blocked.Accessible.name)
        const notes = []
        for (const name of ["day.d1", "day.d2"]) {
            notes.push(findChild(strip(view, name), "blockedNote"))
        }
        verify(notes[0].visible)
        compare(notes[0].text, "✕ Gesperrt: " + said)
        verify(!notes[1].visible)
    }

    // "Fassung 1" deleted: counting would offer "Fassung 2", which is taken.
    function test_a_new_version_is_offered_a_free_name() {
        const view = makeView(1500)
        const board = fake.example()
        board.versions = [{ id: "a", name: "A", active: true }, { id: "b", name: "fassung 3", active: false }]
        fake.board = board
        fake.sessionRevision++

        view.askVersion("new")

        const form = findChild(view, "nameDialog")
        tryCompare(form, "opened", true)
        compare(findChild(form, "nameField").text, "Fassung 4")
    }

    // N-02: a free line says its time and that it stays off the print; a banner its words.
    function test_a_free_line_shows_its_time_and_mark() {
        const view = noteView(1500, [{ kind: "rebuild", note: "Licht", duration: "0:45", no_print: true },
                                     { kind: "banner", note: "Nachtdreh ab hier", duration: "", no_print: false }])

        const rebuild = strip(view, "note.d1.0")
        compare(findChild(rebuild, "title").text, "Umbau")
        compare(findChild(rebuild, "second").text, "Licht")
        compare(findChild(rebuild, "duration").text, "0:45")
        verify(findChild(rebuild, "noPrint").visible)
        verify(rebuild.Accessible.name.includes("Dauer 0:45, nicht im Druck"), rebuild.Accessible.name)
        const banner = strip(view, "note.d1.1")
        compare(findChild(banner, "title").text, "Nachtdreh ab hier")
        verify(!findChild(banner, "second").visible)
        verify(!findChild(banner, "noPrint").visible)
    }

    function test_a_day_off_is_named_and_warns() {
        const view = makeView(1500)
        const board = fake.example()
        Object.assign(board.shown.days[0], { kind: "off", number: null, free: "1:00" })
        Object.assign(board.shown.days[1], { number: 1 })
        fake.board = board
        fake.sessionRevision++
        waitForRendering(view)

        const off = strip(view, "day.d1")
        const next = strip(view, "day.d2")

        verify(findChild(off, "dayKind").visible)
        compare(findChild(off, "dayKind").text, "Drehfrei")
        // Not the warning sign: an empty day off is no fault.
        compare(findChild(off, "dayKind").status, KantePill.State.Off)
        verify(!findChild(off, "summary").text.includes("Drehtag"), findChild(off, "summary").text)
        verify(findChild(off, "summary").text.includes("davon freie Zeilen 1:00"))
        compare(findChild(off, "blockedNote").text, "✕ Drehfreier Tag mit Szenen: 2")
        verify(!findChild(next, "dayKind").visible)
        verify(findChild(next, "summary").text.startsWith("Drehtag 1 ·"), findChild(next, "summary").text)
    }

    // Days off and travel days without a date are told apart by the shooting day before them.
    function test_days_without_date_or_number_are_told_apart() {
        const view = makeView(1500)
        const board = fake.example()
        const free = (id, kind) => Object.assign(fake.day(id, []), { kind: kind, number: null, date: null })
        board.shown.days = [free("d1", "off"), free("d2", "off"), Object.assign(fake.day("d3", [fake.scene("s9", "9", "")]), { number: 1 }),
                            free("d4", "off"), free("d5", "travel")]
        fake.board = board
        fake.sessionRevision++
        waitForRendering(view)
        view.stripMenu(Object.assign({ day: "d3", at: 0 }, fake.scene("s9", "9", "")), strip(view, "strip.s9"))
        const menu = findChild(view, "toDay")

        const names = board.shown.days.map((d, i) => findChild(menu, "toDay." + i).text)

        compare(names.join(", "), "Drehfrei 1 vor Drehtag 1, Drehfrei 2 vor Drehtag 1, Drehtag 1, "
                + "Drehfrei nach Drehtag 1, Reisetag nach Drehtag 1")
    }

    // Double-click on a free line: the small form, with its time and print switch.
    function test_a_double_click_edits_a_free_line() {
        const view = noteView(1500, [{ kind: "break", note: "Mittag", duration: "0:45", no_print: false }])
        fake.apply = null

        mouseDoubleClickSequence(strip(view, "note.d1.0"))

        const form = findChild(view, "lineDialog")
        tryCompare(form, "opened", true)
        compare(findChild(form, "noteField").text, "Mittag")
        compare(findChild(form, "durationField").text, "0:45")
        findChild(form, "durationField").text = "1:00"
        findChild(form, "noPrintSwitch").checked = true
        form.accept()

        compare(edits(), JSON.stringify([{ EditLine: { schedule: "a", day: "d1", at: 0, note: "Mittag",
                                                       duration: "1:00", no_print: true } }]))
    }

    function test_the_insert_menu_offers_kinds_and_kept_lines() {
        const view = makeView(1500)
        const board = fake.example()
        const kept = { kind: "rebuild", note: "Licht", duration: "0:45", no_print: false }
        board.shown.templates = [kept, Object.assign({}, kept, { no_print: true })]
        fake.board = board
        fake.sessionRevision++
        waitForRendering(view)
        view.dayMenu(view.days[0], strip(view, "day.d1"))
        const menu = findChild(view, "insertDay")

        // The kinds, a line, the kept ones, the way to forget one.
        const names = []
        // The menu's skin is an item too, without a height.
        for (let i = 0; i < menu.count - 1; i++) {
            const item = menu.itemAt(i)
            names.push(item.subMenu ? item.subMenu.objectName : item.objectName)
        }
        compare(names.join(), "insert.move,insert.break,insert.rebuild,insert.costume,insert.banner,,template.0,template.1,forgetTemplate")
        compare(findChild(menu, "template.0").text, "Umbau · Licht · 0:45")
        compare(findChild(menu, "template.1").text, "Umbau · Licht · 0:45 · nicht im Druck")
        compare(findChild(menu, "forget.1").text, "Umbau · Licht · 0:45 · nicht im Druck")
        findChild(menu, "template.0").triggered()
        findChild(menu, "insert.costume").triggered()
        const form = findChild(view, "lineDialog")
        tryCompare(form, "opened", true)
        form.accept()
        findChild(menu, "forget.0").triggered()

        compare(edits(), JSON.stringify([
            { InsertLineTemplate: { schedule: "a", day: "d1", at: 2, template: 0 } },
            { AddLine: { schedule: "a", day: "d1", at: 2, kind: "costume", note: "", duration: "",
                         no_print: false } },
            { RemoveLineTemplate: { schedule: "a", template: 0 } }]))
    }

    // A menu made on a board that already keeps a line lists it below the line, too.
    function test_a_kept_line_stands_below_the_kinds_from_the_start() {
        fake.board = fake.example()
        fake.board.shown.templates = [{ kind: "break", note: "", duration: "" }]
        const view = createTemporaryObject(viewComponent, tc, { controller: fake, width: 1500, tierWidth: 1500 })
        waitForRendering(view)
        const menu = findChild(view, "insertDay")

        compare(menu.itemAt(6).objectName, "template.0")
        compare(menu.itemAt(6).text, "Pause")
    }

    // N-03, N-05: the menu opens the dialog with the offered values; the preview follows, and
    // OK sends the edit.
    function test_the_rough_plan_is_asked_with_a_preview() {
        const view = makeView(1500)
        fake.preview = { days: 14, without_length: 3, fallback: "1/8", oversize: ["12"], dated: false }
        view.askVersion("rough")
        const form = findChild(view, "planDialog")
        tryCompare(form, "opened", true)

        compare(findChild(form, "preview").text, "Drehtage: 14\nSzenen ohne Länge: 3 (zählen je 1/8)")
        compare(findChild(form, "oversize").text, "Länger als ein Tag, je ein eigener Tag: 12")
        compare(findChild(form, "limitField").text, "6")
        findChild(form, "measureBox").currentIndex = 1
        findChild(form, "measureBox").activated(1)
        compare(findChild(form, "limitField").text, "10:00")
        form.accept()

        compare(edits(), JSON.stringify([{ RoughPlan: {
            name: "Rohplan", sort: ["shooting-place", "script-place", "setting", "time"],
            by: "planned", limit: "10:00" } }]))
        compare(view.versions.length, 2)
        compare(view.versionId, "v1")
    }

    function test_splitting_dated_days_asks_again() {
        const view = makeView(1500)
        fake.preview = { days: 3, without_length: 0, fallback: "", oversize: [], dated: true }
        view.askVersion("split")
        const form = findChild(view, "planDialog")
        tryCompare(form, "opened", true)
        verify(findChild(form, "weekendSwitch").visible)
        findChild(form, "weekendSwitch").checked = true
        form.accept()

        const sure = findChild(view, "redateDialog")
        tryCompare(sure, "opened", true)
        compare(edits(), "[]")
        sure.accept()
        compare(edits(), JSON.stringify([{ SplitDays: {
            schedule: "a", skip_weekends: true, by: "scenes", limit: "6" } }]))
    }

    // The preview follows the project, and OK goes by it as it is now.
    function test_the_preview_follows_the_project() {
        const view = makeView(1500)
        fake.preview = { days: 14, without_length: 0, struck: 0, fallback: "", oversize: [], dated: false }
        view.askVersion("split")
        const form = findChild(view, "planDialog")
        tryCompare(form, "opened", true)
        findChild(form, "measureBox").currentIndex = 1
        findChild(form, "measureBox").activated(1)

        const board = fake.example()
        board.shown.name = "B"
        fake.board = board
        fake.preview = { days: 40, without_length: 0, struck: 2, fallback: "", oversize: [], dated: false }
        fake.sessionRevision++

        compare(findChild(form, "preview").text, "Drehtage: 40\nGestrichene Szenen: 2, zählen nicht")
        compare(findChild(form, "measureBox").currentIndex, 1)
        compare(findChild(form, "limitField").text, "10:00")

        // Dates given without a word to the dialog: OK still asks.
        fake.preview = { days: 40, without_length: 0, struck: 0, fallback: "", oversize: [], dated: true }
        form.accept()
        const sure = findChild(view, "redateDialog")
        tryCompare(sure, "opened", true)
        compare(edits(), "[]")
        sure.close()
    }

    function test_cancel_of_the_second_question_returns_to_the_first() {
        const view = makeView(1500)
        fake.preview = { days: 3, without_length: 0, struck: 0, fallback: "", oversize: [], dated: true }
        view.askVersion("split")
        const form = findChild(view, "planDialog")
        tryCompare(form, "opened", true)
        findChild(form, "measureBox").currentIndex = 1
        findChild(form, "measureBox").activated(1)
        findChild(form, "limitField").text = "8:00"
        findChild(form, "weekendSwitch").checked = true
        form.accept()

        const sure = findChild(view, "redateDialog")
        tryCompare(sure, "opened", true)
        // Another program changes the project while the question is open.
        fake.preview = { days: 9, without_length: 0, struck: 0, fallback: "", oversize: [], dated: true }
        fake.sessionRevision++
        sure.reject()

        tryCompare(form, "opened", true)
        compare(findChild(form, "preview").text.split("\n")[0], "Drehtage: 9")
        compare(findChild(form, "measureBox").currentIndex, 1)
        compare(findChild(form, "limitField").text, "8:00")
        verify(findChild(form, "weekendSwitch").checked)
        compare(edits(), "[]")
        form.reject()
    }

    function test_a_jump_to_a_scene_on_no_day_unfolds_the_column() {
        const view = makeView(900)
        const column = findChild(view, "openColumn")
        verify(!column.visible)
        view.bookOrder = true

        view.jump("s4")

        tryCompare(column, "visible", true)
        tryCompare(findChild(view, "strip.s4"), "activeFocus", true)
        mouseClick(findChild(view, "openGrip"))
        tryCompare(column, "visible", false)
    }

    function test_the_scenes_on_no_day_are_sorted_by_the_chosen_keys() {
        const view = makeView(1500)
        mouseClick(findChild(view, "sortOpen"))
        const form = findChild(view, "planDialog")
        tryCompare(form, "opened", true)
        // The rules' rows are a repeater's: found below their column, not below the dialog.
        const rule = findChild(findChild(form, "sortRules"), "rule0")
        rule.currentIndex = 3
        rule.activated(3)
        form.accept()

        tryCompare(fake, "sorted", ["setting"])
        compare(findChild(view, "sortOpen").text, "Sortiert: Innen/Außen")
        view.sortOpen([])
    }

    function test_the_book_order_shows_every_scene_with_its_day() {
        const view = makeView(1500)
        mouseClick(findChild(view, "bookOrder"))
        const book = findChild(view, "bookRows")
        tryCompare(book, "visible", true)
        verify(!findChild(view, "dayRows").visible)
        tryVerify(() => book.height > 0)
        book.forceLayout()

        compare(findChild(findChild(book, "book.s1"), "bookDay").text, "Drehtag 1 · 15.03.2027")
        compare(findChild(findChild(book, "book.s4"), "bookDay").text, "nicht disponiert")
        mouseClick(findChild(book, "book.s3"))
        compare(fake.sceneId, "s3")
        compare(edits(), "[]")

        mouseDoubleClickSequence(findChild(book, "book.s2"))
        tryCompare(findChild(view, "dayRows"), "visible", true)
        tryCompare(strip(view, "strip.s2"), "activeFocus", true)
    }
}
