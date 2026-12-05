import QtQuick
import QtTest
import Kante
import "../../qml"

// ScreenplayView, the comparison of two states of the screenplay (DB-42): von / bis, the
// scenes with their status, the lines of the one chosen side by side (VersionsBase).
VersionsBase {
    id: tc
    name: "VersionCompare"

    // DB-42: von / bis, the scenes with a word for what became of them, the lines of the one chosen.
    function test_the_comparison_lists_scenes_with_their_status() {
        lockedTwice()
        const view = make()

        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        compare(findChild(dialog, "fromBox").currentText, "Drehfassung")
        compare(findChild(dialog, "toBox").currentText, "Aktuelles Buch")
        compare(fake.calls[fake.calls.length - 1], "compare:v0>")
        compare(dialog.rows.count, 4)
        compare(row(dialog, 0).meta, "geändert")
        compare(row(dialog, 1).meta, "verschoben")
        compare(row(dialog, 2).meta, "gestrichen")
        compare(row(dialog, 3).meta, "neu")
        dialog.close()
    }

    // The old state is the left column, the new one the right: removed lines left and struck
    // through, added lines right and underlined, level with each other; both say so in words.
    function test_removed_lines_stand_left_and_added_lines_right_on_one_level() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const first = row(dialog, 0)
        const removed = findChild(first, "line.old")
        const added = findChild(first, "line.new")
        verify(removed && added)
        compare(removed.Accessible.name, "gestrichen Er kommt an.")
        compare(added.Accessible.name, "neu Sie kommt an.")
        verify(removed.children[1].font.strikeout)
        verify(added.children[1].font.underline)
        verify(!added.children[1].font.strikeout)

        tryVerify(() => removed.mapToItem(first, 0, 0).x < added.mapToItem(first, 0, 0).x)
        compare(removed.mapToItem(first, 0, 0).y, added.mapToItem(first, 0, 0).y)
        dialog.close()
    }

    // One change is one row: when three lines replace one, the next removed line stands level
    // with the first line of its own replacement, not beside the second new line of the first.
    function test_each_change_starts_level_on_both_sides() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const first = row(dialog, 0)
        tryVerify(() => allChildren(first, "line.old").length === 2 && allChildren(first, "line.new").length === 4)
        const ys = name => allChildren(first, name).map(l => l.mapToItem(first, 0, 0).y)
        tryVerify(() => ys("line.old")[1] > ys("line.old")[0])
        const old = ys("line.old")
        const now = ys("line.new")
        // Old lines: "Er kommt an." (change 1) and "Er geht." (change 2); new lines: three, then one.
        compare(old[0], now[0])
        verify(now[2] > now[0])
        compare(old[1], now[3])
        verify(old[1] > old[0])
        dialog.close()
    }

    // Old `[H, a, b, c, d]`, new `[H, a, c, Y]`: `b` goes alone, `Y` replaces `d` and stands level
    // with it, not with `b` (the lines between them are common ones).
    function test_changes_apart_are_not_one_hunk() {
        const view = make()
        const out = view.compareDialog.hunks({ lines: [
            { change: "removed", line: 2, text: "b", group: 0 },
            { change: "removed", line: 4, text: "d", group: 1 },
            { change: "added", line: 3, text: "Y", group: 1 }] })
        compare(out, [{ removed: ["b"], added: [] }, { removed: ["d"], added: ["Y"] }])
    }

    // The heads: the old heading left, the new one right.
    function test_the_left_head_is_the_old_heading() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const first = row(dialog, 0)
        compare(findChild(first, "head.old").text, "1 INT. SAAL - NACHT · geändert")
        compare(findChild(first, "head.new").text, "1 INT. SAAL - TAG · geändert")
        dialog.close()
    }

    // A removed scene has a gap on the right, a new one on the left.
    function test_removed_and_new_scenes_leave_a_gap_on_the_other_side() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const gone = row(dialog, 2)
        compare(findChild(gone, "head.old").text, "3 INT. KELLER · gestrichen")
        compare(findChild(gone, "head.new").text, "")
        compare(findChild(gone, "head.new").Accessible.name, "Nicht in dieser Fassung")
        verify(findChild(gone, "line.old") !== null)
        verify(findChild(gone, "line.new") === null)

        const came = row(dialog, 3)
        compare(findChild(came, "head.old").text, "")
        compare(findChild(came, "head.new").text, "4 INT. DACH · neu")
        verify(findChild(came, "line.old") === null)
        dialog.close()
    }

    // A moved scene says so in words in both columns (DB-44), and marks no line.
    function test_a_moved_scene_says_so_in_both_columns() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const moved = row(dialog, 1)
        compare(findChild(moved, "head.old").text, "2 EXT. HOF - NACHT · verschoben")
        compare(findChild(moved, "head.new").text, "2 EXT. HOF - NACHT · verschoben")
        verify(findChild(moved, "line.old") === null)
        verify(findChild(moved, "line.new") === null)
        dialog.close()
    }

    // One list holds both columns: they scroll together, each side is as wide as the other.
    function test_both_columns_share_one_list_and_one_width() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        const first = row(dialog, 0)
        tryVerify(() => findChild(first, "head.old").width > 150)
        tryVerify(() => findChild(first, "head.new").width === findChild(first, "head.old").width)
        compare(findChild(first, "head.old").parent, findChild(first, "head.new").parent)
        dialog.close()
    }

    function test_clicking_or_the_arrow_keys_change_the_scene() {
        lockedTwice()
        const view = make()
        view.askCompare("v0")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)
        dialog.rows.forceActiveFocus()
        compare(dialog.rows.currentIndex, 0)

        keyClick(Qt.Key_Down)
        compare(dialog.rows.currentIndex, 1)
        keyClick(Qt.Key_Down)
        compare(dialog.rows.currentIndex, 2)
        keyClick(Qt.Key_Up)
        compare(dialog.rows.currentIndex, 1)
        mouseClick(row(dialog, 3))
        compare(dialog.rows.currentIndex, 3)
        dialog.close()
    }

    // Another "from" or "to" compares again.
    function test_choosing_another_state_compares_again() {
        lockedTwice()
        const view = make()
        view.askCompare("")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        // Without a choice the last version against now.
        compare(findChild(dialog, "fromBox").currentText, "Nachdreh")

        const to = findChild(dialog, "toBox")
        to.currentIndex = 1
        to.activated(1)

        compare(fake.calls[fake.calls.length - 1], "compare:v1>v1")
        dialog.close()
    }

    function test_without_versions_the_comparison_says_so() {
        const view = make()

        view.askCompare("")
        const dialog = view.compareDialog
        tryCompare(dialog, "opened", true)

        verify(findChild(dialog, "noVersions").visible)
        compare(findChild(dialog, "noVersions").text, "Keine gesperrten Fassungen.")
        compare(dialog.scenes.length, 0)
        dialog.close()
    }
}
