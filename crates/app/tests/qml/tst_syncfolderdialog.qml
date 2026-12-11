import QtQuick
import QtTest
import "../../qml"

// SyncFolderDialog: browses the server's folders, goes back up, makes a new folder (the
// project's title is the suggestion) and links the project to the one on view.
TestCase {
    id: tc
    name: "SyncFolderDialog"
    width: 900
    height: 700
    when: windowShown
    visible: true

    FakeSyncController { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: pickerComponent
        SyncFolderDialog {
            texts: de
            controller: fake
            suggestion: "Wartburg"
        }
    }

    function init() {
        fake.calls = []
        fake.syncFolders = ""
        fake.syncMessage = ""
    }

    function make() {
        const picker = createTemporaryObject(pickerComponent, tc)
        verify(picker)
        picker.open()
        tryVerify(() => picker.dialog.opened)
        return picker
    }

    function test_it_opens_on_the_top_and_waits_for_the_listing() {
        const picker = make()

        compare(fake.calls, [["syncBrowse", ""]])
        verify(picker.loading)
        verify(!picker.dialog.acceptEnabled)

        fake.listing("", ["Filme", "Privat"])

        verify(!picker.loading)
        compare(picker.names, ["Filme", "Privat"])
        compare(findChild(picker.dialog.contentItem, "folderPath").text, "Oberster Ordner")
        verify(!picker.dialog.acceptEnabled, "the top cannot be chosen")
        picker.dialog.close()
    }

    function test_opening_a_folder_browses_into_it_and_back_up() {
        const picker = make()
        fake.listing("", ["Filme", "Privat"])

        picker.openRow(0)
        compare(picker.path, "Filme")
        compare(fake.calls[1], ["syncBrowse", "Filme"])
        fake.listing("Filme", ["Wartburg"])
        compare(picker.names, ["Wartburg"])
        verify(picker.dialog.acceptEnabled)

        // Row 0 is ".." now; row 1 the folder.
        picker.openRow(1)
        compare(picker.path, "Filme/Wartburg")
        fake.listing("Filme/Wartburg", [])
        picker.openRow(0)
        compare(picker.path, "Filme")
        compare(fake.calls[fake.calls.length - 1], ["syncBrowse", "Filme"])
        picker.dialog.close()
    }

    function test_up_from_a_folder_in_the_top_goes_to_the_top() {
        const picker = make()
        fake.listing("", ["Filme", "Privat"])
        picker.openRow(1)
        fake.listing("Privat", [])

        picker.openRow(0)

        compare(picker.path, "")
        compare(fake.calls[fake.calls.length - 1], ["syncBrowse", ""])
        picker.dialog.close()
    }

    function test_the_top_has_no_up_row() {
        const picker = make()
        fake.listing("", ["Filme"])

        compare(findChild(picker.dialog.contentItem, "folderList").count, 1)
        picker.dialog.close()
    }

    function test_choosing_links_the_folder_on_view() {
        const picker = make()
        fake.listing("", ["Filme"])
        picker.openRow(0)
        fake.listing("Filme", [])

        picker.dialog.accept()

        compare(fake.calls[fake.calls.length - 1], ["syncChoose", "Filme"])
    }

    function test_a_new_folder_starts_with_the_title() {
        const picker = make()
        fake.listing("", ["Filme"])
        picker.openRow(0)
        fake.listing("Filme", [])

        const button = findChild(picker.dialog.footer, "newFolder") || findChild(picker.dialog, "newFolder")
        verify(button)
        button.clicked()
        const field = findChild(picker.dialog.contentItem, "newName")
        compare(field.text, "Wartburg")

        findChild(picker.dialog.contentItem, "createFolder").clicked()

        compare(fake.calls[fake.calls.length - 1], ["syncMakeFolder", "Filme", "Wartburg"])
        compare(picker.path, "Filme/Wartburg")
        picker.dialog.close()
    }

    function test_up_from_a_new_nested_folder_goes_to_its_parent() {
        const picker = make()
        fake.listing("", ["Filme"])
        picker.openRow(0)
        fake.listing("Filme", [])
        findChild(picker.dialog.contentItem, "newName").text = "A/B"

        picker.create()
        fake.listing("Filme/A/B", [])
        picker.openRow(0)

        compare(picker.path, "Filme/A")
        compare(fake.calls[fake.calls.length - 1], ["syncBrowse", "Filme/A"])
        picker.dialog.close()
    }

    function test_cancelling_links_nothing() {
        const picker = make()
        fake.listing("", ["Filme"])

        picker.dialog.reject()

        compare(fake.calls, [["syncBrowse", ""]])
    }

    function test_a_failure_shows_in_the_dialog() {
        const picker = make()
        const error = findChild(picker.dialog.contentItem, "folderError")
        verify(!error.visible)

        fake.syncMessage = "Der Server ist nicht erreichbar."

        verify(error.visible)
        picker.dialog.close()
    }

    function test_choosing_is_grey_while_syncing() {
        const picker = make()
        fake.listing("", ["Filme"])
        picker.openRow(0)
        fake.listing("Filme", [])
        verify(picker.dialog.acceptEnabled)

        fake.syncState = "busy"

        verify(!picker.dialog.acceptEnabled)
        fake.syncState = ""
        picker.dialog.close()
    }

    // The rows as a person uses them: the pointer and the keyboard, not openRow.
    function rowAt(picker, index) {
        const list = findChild(picker.dialog.contentItem, "folderList")
        tryVerify(() => list.itemAtIndex(index) !== null)
        return list.itemAtIndex(index)
    }

    function test_a_double_click_opens_a_folder() {
        const picker = make()
        fake.listing("", ["Filme", "Privat"])

        mouseDoubleClickSequence(rowAt(picker, 1))

        compare(picker.path, "Privat")
        picker.dialog.close()
    }

    function test_enter_after_a_click_opens_the_folder() {
        const picker = make()
        fake.listing("", ["Filme", "Privat"])

        mouseClick(rowAt(picker, 1))
        keyClick(Qt.Key_Return)

        compare(picker.path, "Privat")
        picker.dialog.close()
    }

    function test_rows_end_left_of_the_scroll_bar() {
        const picker = make()
        const names = []
        for (let i = 0; i < 40; i++) {
            names.push("Ordner " + i)
        }
        fake.listing("", names)

        const list = findChild(picker.dialog.contentItem, "folderList")
        const row = rowAt(picker, 1)
        const bar = findChild(list, "kanteScrollBar")
        verify(bar)
        tryVerify(() => bar.visible)

        const rowRight = row.mapToItem(list, row.width, 0).x
        const barLeft = bar.mapToItem(list, 0, 0).x
        verify(rowRight <= barLeft, "row right " + rowRight + " > bar left " + barLeft)
        picker.dialog.close()
    }
}
