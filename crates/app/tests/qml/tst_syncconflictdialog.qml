import QtQuick
import QtTest
import "../../qml"

// SyncConflictDialog: one row per file with the way it clashed and a choice (mine by default);
// Apply hands the choices on, Later hands on nothing; a case clash has no choice.
TestCase {
    id: tc
    name: "SyncConflictDialog"
    width: 900
    height: 600
    when: windowShown
    visible: true

    FakeSyncController { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: askComponent
        SyncConflictDialog {
            texts: de
            controller: fake
        }
    }

    function init() {
        fake.calls = []
        fake.syncConflicts = JSON.stringify([
            { path: "szene-12.fountain", kind: "bothChanged", choose: true },
            { path: "plan.yaml", kind: "deletedHereChangedThere", choose: true },
            { path: "Bild.png", kind: "caseClash", choose: false }
        ])
    }

    function make() {
        const ask = createTemporaryObject(askComponent, tc)
        verify(ask)
        ask.open()
        tryVerify(() => ask.dialog.opened)
        return ask
    }

    function test_it_lists_a_row_per_file_with_its_kind() {
        const ask = make()

        compare(ask.dialog.title, "Konflikte beim Abgleich")
        compare(ask.rows.length, 3)
        compare(ask.dialog.acceptText, "Übernehmen")
        compare(ask.dialog.rejectText, "Später")
        ask.dialog.close()
    }

    function test_apply_hands_on_mine_by_default() {
        const ask = make()

        ask.dialog.accept()

        compare(fake.calls.length, 1)
        compare(fake.calls[0][0], "syncResolve")
        compare(JSON.parse(fake.calls[0][1]), [
            { path: "szene-12.fountain", keep: "mine" },
            { path: "plan.yaml", keep: "mine" }
        ])
    }

    function test_apply_hands_on_the_picked_version() {
        const ask = make()

        const next = Object.assign({}, ask.picks)
        next["plan.yaml"] = 1
        ask.picks = next
        ask.dialog.accept()

        compare(JSON.parse(fake.calls[0][1])[1], { path: "plan.yaml", keep: "theirs" })
    }

    function test_the_choice_control_sets_the_pick() {
        const ask = make()
        const first = findChild(ask.dialog.contentItem, "conflictChoice")
        verify(first, "the first row has its choice")

        first.activated(1)

        compare(ask.picks["szene-12.fountain"], 1)
        ask.dialog.close()
    }

    function test_later_hands_on_nothing() {
        const ask = make()

        ask.dialog.reject()

        compare(fake.calls, [])
        verify(!ask.dialog.opened)
    }

    function test_a_case_clash_has_no_choice() {
        const ask = make()

        const clash = ask.rows[2]
        compare(clash.choose, false)
        ask.dialog.close()
        fake.syncConflicts = JSON.stringify([clash])
        ask.open()
        tryVerify(() => ask.dialog.opened)
        ask.dialog.accept()

        compare(fake.calls, [])
    }

    function test_apply_is_grey_while_syncing() {
        const ask = make()
        verify(ask.dialog.acceptEnabled !== false)

        fake.syncState = "busy"

        compare(ask.dialog.acceptEnabled, false)
        fake.syncState = ""
        ask.dialog.close()
    }
}
