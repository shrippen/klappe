import QtQuick
import QtTest
import Kante
import "../../qml"

// ScreenplayView, the locked versions (DB-40 to DB-42, DB-44): the "Fassung" menu with its
// list, the dialog that locks, the question before a version is deleted and the marks of the
// revision in the text. The session's rules are tested in services; the fake answers as the
// controller words them (VersionsBase).
VersionsBase {
    id: tc
    name: "Versions"

    // DB-40: the button stands beside the layout switch, grey without a screenplay.
    function test_the_button_needs_a_screenplay() {
        const view = make()
        const button = view.versionMenu

        compare(button.text, "Fassung")
        verify(button.enabled)

        fake.scriptText = ""
        verify(!button.enabled)
    }

    function test_the_menu_without_versions_offers_only_to_lock() {
        const view = make()

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        compare(item(view, "lockVersion").text, "Fassung sperren …")
        verify(item(view, "lockVersion").enabled)
        compare(item(view, "compareVersions").text, "Vergleichen …")
        verify(!item(view, "compareVersions").enabled)
        verify(!item(view, "showRevisions").enabled)
        verify(item(view, "version.v0") === null)
        view.versionMenu.menu.close()
    }

    // The list: name and date in the row, the colour as a swatch with its name.
    function test_the_menu_lists_the_versions_with_colour_name_and_date() {
        lockedTwice()
        const view = make()

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        const row = item(view, "version.v1")
        verify(row)
        compare(row.text, "Nachdreh")
        compare(row.valueText, "25.11.2026")
        compare(row.Accessible.name, "Nachdreh, Blau, 25.11.2026")
        verify(findChild(row, "swatch.v1"))
        verify(item(view, "compareVersions").enabled)
        compare(item(view, "removeVersion.v0").text, "Löschen …")
        view.versionMenu.menu.close()
    }

    function test_a_row_compares_that_version_with_the_book_now() {
        lockedTwice()
        const view = make()

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        choose(view.versionMenu, "version.v0")

        verify(view.compareDialog.visible)
        compare(fake.calls[fake.calls.length - 1], "compare:v0>")
        view.compareDialog.close()
    }

    // DB-40: a small dialog with the name and the note; an empty or used name is told at the field.
    function test_the_lock_dialog_asks_for_a_name_and_says_what_it_does() {
        const view = make()

        view.askLock()
        const dialog = view.lockDialog
        tryCompare(dialog, "opened", true)
        compare(dialog.title, "Fassung sperren")
        compare(findChild(dialog, "versionHint").text, "Speichert das Projekt und sperrt Szenennummern")
        verify(!findChild(dialog, "versionError").visible)
        verify(dialog.nameField.activeFocus)
        dialog.close()
    }

    function test_an_empty_name_is_refused_at_the_field() {
        const view = make()
        view.askLock()
        const dialog = view.lockDialog
        tryCompare(dialog, "opened", true)

        dialog.accept()

        tryVerify(() => dialog.visible)
        compare(findChild(dialog, "versionError").text, "Eine Fassung braucht einen Namen.")
        verify(findChild(dialog, "versionError").visible)
        verify(dialog.nameField.invalid)
        compare(view.versions.length, 0)

        // Typing takes the message away.
        dialog.nameField.text = "Drehfassung"
        verify(!findChild(dialog, "versionError").visible)
        dialog.close()
    }

    function test_a_used_name_is_refused_and_a_free_one_locks() {
        lockedTwice()
        const view = make()
        view.askLock()
        const dialog = view.lockDialog
        tryCompare(dialog, "opened", true)

        dialog.nameField.text = "drehfassung"
        dialog.accept()
        tryVerify(() => dialog.visible && findChild(dialog, "versionError").visible)
        compare(findChild(dialog, "versionError").text, "Den Namen „drehfassung“ gibt es schon")
        compare(view.versions.length, 2)

        dialog.nameField.text = "Schnitt"
        dialog.accept()
        tryVerify(() => !dialog.visible)
        compare(view.versions.length, 3)
        compare(view.versions[2].name, "Schnitt")
        compare(view.nextRevision.color, "yellow")
    }

    // What was typed goes to the session before the lock saves it.
    function test_the_lock_sends_the_typing_first() {
        const view = make()

        view.area.forceActiveFocus()
        view.area.insert(view.area.length, "Mehr.\n")
        view.askLock()

        compare(fake.scriptText, tc.book + "Mehr.\n")
        view.lockDialog.close()
    }

    function test_delete_asks_first_and_removes_on_yes() {
        lockedTwice()
        const view = make()
        const ask = view.removeDialog

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        item(view, "removeVersion.v0").clicked()
        tryCompare(ask, "opened", true)

        compare(findChild(ask, "question").text,
                "Fassung „Drehfassung“ löschen? Ihr Text geht verloren; die Szenennummern bleiben gesperrt.")
        compare(view.versions.length, 2)

        ask.accept()
        tryVerify(() => view.versions.length === 1)
        compare(view.versions[0].id, "v1")
        compare(fake.calls[fake.calls.length - 1], "remove:v0")
    }

    function test_delete_of_a_version_with_pages_warns_of_new_colours() {
        lockedTwice()
        const view = make()
        const ask = view.removeDialog

        ask.ask({ id: "v0", name: "Drehfassung", hasPages: true })
        tryCompare(ask, "opened", true)

        compare(findChild(ask, "question").text,
                "Fassung „Drehfassung“ löschen? Ihr Text geht verloren; die Szenennummern bleiben gesperrt."
                + " Seiten können danach eine andere Revisionsfarbe haben.")
        ask.close()
    }

    // The last version kept the page starts: without it the book is laid out anew, so the
    // window must ask for the new layout (the real call changes nothing else it could notice).
    function test_deleting_a_version_lays_the_book_out_anew() {
        lockedTwice()
        const view = make()
        const before = fake.layouts

        view.removeDialog.ask(view.versions[1])
        tryCompare(view.removeDialog, "opened", true)
        view.removeDialog.accept()

        tryVerify(() => view.versions.length === 1)
        verify(fake.layouts > before)
        verify(!view.stale)
    }

    // The Delete key asks like the button: the menu closes first.
    function test_the_delete_key_closes_the_menu_and_asks() {
        lockedTwice()
        const view = make()

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        const row = item(view, "version.v0")
        row.forceActiveFocus()
        keyClick(Qt.Key_Delete)

        tryCompare(view.removeDialog, "opened", true)
        verify(!view.versionMenu.menu.visible)
        compare(view.removeDialog.version.id, "v0")
        view.removeDialog.close()
    }

    function test_delete_can_be_declined() {
        lockedTwice()
        const view = make()

        view.removeDialog.ask(view.versions[0])
        tryCompare(view.removeDialog, "opened", true)
        view.removeDialog.reject()
        tryVerify(() => !view.removeDialog.visible)

        compare(view.versions.length, 2)
        verify(!fake.calls.includes("remove:v0"))
    }

    // DB-41: an `*` and a stroke at the left of every line new or changed since the last
    // version, in the colour of the running revision.
    function test_changed_lines_get_a_mark_in_the_colour_of_the_revision() {
        lockedTwice()
        fake.revision = [2, 6]
        const view = make()

        const marks = findChild(view.area, "revisionMarks")
        compare(view.revisionLines.join(), "2,6")
        compare(view.nextRevision.color, "pink")
        const a = view.area.positionToRectangle(view.doc.lineStart(2))
        const placed = []
        for (let i = 0; i < marks.children.length; i++) {
            if (marks.children[i].objectName === "revisionMark") {
                placed.push(marks.children[i])
            }
        }
        compare(placed.length, 2)
        compare(placed[0].y, a.y)
        verify(placed[0].visible)
        compare(placed[0].Accessible.name, "Seit der letzten Fassung geändert")
        compare(marks.ranges[1].from, view.doc.lineStart(6))
        // K-58: the mark is the one of the colour: pink is the third, `+`.
        compare(marks.mark, "+")
        compare(placed[0].children[1].text, "+")
    }

    // The swatch and the marks take Kante's revision colours by the file's names.
    function test_the_revision_colours_are_kantes() {
        lockedTwice()
        const view = make()
        verify(KanteStyle.revisions.length === 9)

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        compare(findChild(item(view, "version.v1"), "swatch.v1").swatchColor, KanteStyle.revisionColor("blue"))
        compare(findChild(item(view, "version.v0"), "swatch.v0").swatchColor, KanteStyle.revisionColor("white"))
        view.versionMenu.menu.close()
    }

    function test_without_a_version_nothing_is_marked() {
        fake.revision = [2]
        const view = make()

        compare(view.revisionLines.length, 0)
        compare(fake.revisions, 0)
    }

    // The menu's switch hides the marks and shows them again.
    function test_the_switch_hides_the_marks() {
        lockedTwice()
        fake.revision = [2]
        const view = make()
        compare(view.revisionLines.length, 1)

        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        verify(item(view, "showRevisions").checked)
        choose(view.versionMenu, "showRevisions")
        compare(view.showRevisions, false)
        compare(view.revisionLines.length, 0)

        choose(view.versionMenu, "showRevisions")
        compare(view.showRevisions, true)
        compare(view.revisionLines.length, 1)
        view.versionMenu.menu.close()
    }

    // DN-02: the marks are made anew after the rest, not with every key.
    function test_typing_marks_anew_only_after_the_rest() {
        lockedTwice()
        fake.revision = [2]
        const view = make()
        const before = fake.revisions

        view.area.forceActiveFocus()
        view.area.insert(view.area.length, "a")
        view.area.insert(view.area.length, "b")
        view.area.insert(view.area.length, "c")
        compare(fake.revisions, before)
        verify(findChild(view.area, "revisionMarks").stale)

        fake.revision = [2, 6]
        tryVerify(() => view.revisionLines.length === 2)
        verify(!findChild(view.area, "revisionMarks").stale)
    }

    // DN-02: the marks keep the places of the last layout while typing; a mark is not placed
    // anew with every key (it cost 470 ms a key at 3000 marks).
    function test_typing_does_not_place_the_marks_anew() {
        lockedTwice()
        fake.revision = [2]
        const view = make()
        const marks = findChild(view.area, "revisionMarks")
        const at = marks.ranges[0].from
        compare(at, view.doc.lineStart(2))

        view.area.forceActiveFocus()
        view.area.cursorPosition = 0
        view.area.insert(0, "xx")

        verify(view.stale)
        compare(marks.ranges[0].from, at)
        tryVerify(() => !view.stale)
        compare(marks.ranges[0].from, at + 2)
    }

    // A line the text no longer has gets no mark.
    function test_a_line_beyond_the_text_has_no_range() {
        const view = make()

        view.doc.load("ab\n\ncd")
        compare(view.lineRanges([0, 2]).map(r => r.from + ":" + r.to).join(), "0:2,4:6")
        view.doc.load("ab\ncd")
        compare(view.lineRanges([1, 9]).map(r => r.from).join(), "3,-1")
    }

    // The marks at the end of the text: the empty last line is a line, one more is none.
    function test_the_marks_at_the_end_of_the_text() {
        lockedTwice()
        fake.revision = [0, 2, 3]
        const view = make()

        view.doc.load("ab\n\n")
        view.readRevision()

        compare(view.revisionRanges.map(r => r.from + ":" + r.to).join(), "0:2,4:4,-1:-1")
    }

    // The words of the English surface.
    TestTexts { id: en; language: "en" }

    function test_the_english_menu() {
        lockedTwice()
        const view = make()
        view.texts = en

        compare(view.versionMenu.text, "Version")
        view.versionMenu.menu.popup()
        tryCompare(view.versionMenu.menu, "visible", true)
        compare(item(view, "lockVersion").text, "Lock version …")
        compare(item(view, "version.v1").valueText, "11/25/2026")
        compare(item(view, "showRevisions").text, "Show revisions")
        view.versionMenu.menu.close()
    }
}
