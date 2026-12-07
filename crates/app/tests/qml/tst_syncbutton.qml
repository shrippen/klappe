import QtQuick
import QtTest
import "../../qml"

// SyncButton: only a linked project has it; the text follows the state; a click syncs, or asks
// for the dialog when conflicts or a kept plan wait.
TestCase {
    id: tc
    name: "SyncButton"
    width: 600
    height: 200
    when: windowShown
    visible: true

    FakeSyncController { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: buttonComponent
        SyncButton {
            texts: de
            controller: fake
        }
    }

    SignalSpy { id: conflictSpy; signalName: "conflictsRequested" }
    SignalSpy { id: heldSpy; signalName: "heldRequested" }

    function init() {
        fake.calls = []
        fake.syncState = ""
        fake.syncConflicts = ""
        fake.syncLast = 0
    }

    function make() {
        const button = createTemporaryObject(buttonComponent, tc)
        verify(button)
        conflictSpy.target = button
        conflictSpy.clear()
        heldSpy.target = button
        heldSpy.clear()
        return button
    }

    function test_it_is_hidden_without_a_link() {
        const button = make()

        verify(!button.visible)
        fake.syncState = "ok"
        verify(button.visible)
        fake.loaded = false
        verify(!button.visible)
        fake.loaded = true
    }

    function test_the_text_follows_the_state() {
        const button = make()
        const words = { ok: "Abgeglichen", busy: "Gleicht ab …", offline: "Offline", error: "Fehler", held: "Bestätigen", heldSkipped: "Löschen angehalten" }

        for (const state in words) {
            fake.syncState = state
            compare(button.text, words[state])
        }
        fake.syncConflicts = JSON.stringify([{ path: "a", kind: "bothChanged", choose: true }, { path: "b", kind: "bothAdded", choose: true }])
        fake.syncState = "conflicts"
        compare(button.text, "Konflikte: 2")
    }

    function test_the_tooltip_names_the_last_sync() {
        const button = make()
        fake.syncState = "ok"

        verify(button.tipText.indexOf("noch nicht") >= 0)
        fake.syncLast = Date.now()
        verify(button.tipText.indexOf("noch nicht") < 0)
    }

    function test_a_click_syncs() {
        const button = make()
        fake.syncState = "ok"

        button.clicked()

        compare(fake.calls, [["syncNow"]])
    }

    function test_a_click_while_syncing_does_nothing() {
        const button = make()
        fake.syncState = "busy"

        button.clicked()

        compare(fake.calls, [])
    }

    function test_conflicts_open_their_dialog() {
        const button = make()
        fake.syncState = "conflicts"

        button.clicked()

        compare(conflictSpy.count, 1)
        compare(fake.calls, [])
    }

    function test_a_kept_plan_opens_its_dialog() {
        const button = make()
        fake.syncState = "held"

        button.clicked()

        compare(heldSpy.count, 1)
        compare(fake.calls, [])
    }

    function test_after_do_nothing_a_click_syncs_again() {
        const button = make()
        fake.syncState = "heldSkipped"

        button.clicked()

        compare(fake.calls, [["syncNow"]])
        compare(heldSpy.count, 0)
    }
}
