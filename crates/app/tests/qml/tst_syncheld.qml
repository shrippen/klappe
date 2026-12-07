import QtQuick
import QtTest
import "../../qml"

// SyncHeldDialog: the plan a run kept back; Delete carries it out, Do nothing drops it.
TestCase {
    id: tc
    name: "SyncHeldDialog"
    width: 900
    height: 600
    when: windowShown
    visible: true

    FakeSyncController { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: askComponent
        SyncHeldDialog {
            texts: de
            controller: fake
        }
    }

    function init() {
        fake.calls = []
        fake.syncHeld = JSON.stringify({
            reason: "mostGone", side: "here",
            steps: [{ path: "a.fountain", action: "deleteThere" }, { path: "b.yaml", action: "deleteThere" }]
        })
    }

    function make() {
        const ask = createTemporaryObject(askComponent, tc)
        verify(ask)
        ask.open()
        tryVerify(() => ask.dialog.opened)
        return ask
    }

    function test_it_says_why_and_lists_the_files() {
        const ask = make()

        compare(ask.dialog.title, "Abgleich angehalten")
        compare(findChild(ask.dialog.contentItem, "heldReason").text,
                "Hier fehlt mehr als die Hälfte der Dateien vom letzten Abgleich. Der Abgleich würde sie auch auf dem Server löschen.")
        compare(ask.held.steps.length, 2)
        compare(findChild(ask.dialog.contentItem, "heldAction").text, "auf dem Server löschen")
        compare(ask.dialog.acceptText, "Löschen")
        compare(ask.dialog.rejectText, "Nichts tun")
        ask.dialog.close()
    }

    function test_delete_confirms_the_plan() {
        const ask = make()

        ask.dialog.accept()

        compare(fake.calls, [["syncConfirm"]])
    }

    function test_do_nothing_drops_the_plan() {
        const ask = make()

        ask.dialog.reject()

        compare(fake.calls, [["syncDiscard"]])
    }

    function test_delete_is_grey_while_syncing() {
        const ask = make()
        verify(ask.dialog.acceptEnabled !== false)

        fake.syncState = "busy"

        compare(ask.dialog.acceptEnabled, false)
        fake.syncState = ""
        ask.dialog.close()
    }
}
