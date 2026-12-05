import QtQuick
import QtTest
import "../../qml"

// ProjectFolderForm in the project dialog (D-67): the title with its Rename button, the folder
// with its three actions, the hint for a draft, and the reason of a refusal.
TestCase {
    id: tc
    name: "ProjectFolderForm"
    width: 800
    height: 600
    when: windowShown
    visible: true

    QtObject {
        id: fake
        property string status: ""
        property bool accept: true
        property var calls: []

        function renameFolder(title) {
            calls.push(["renameFolder", title])
            return answer()
        }
        function moveFolder(parent) {
            calls.push(["moveFolder", parent])
            return answer()
        }
        function clearStatus() { status = "" }
        function answer() {
            if (!accept) {
                status = "Zugriff verweigert"
            }
            return accept
        }
    }

    TestTexts { id: de; language: "de" }

    readonly property var plain: ({ path: "/home/a/Filme/Wartburg.klappe", short: "~/Filme/Wartburg.klappe",
                                    url: "file:///home/a/Filme/Wartburg.klappe", draft: false, matches: true })
    readonly property var draft: ({ path: "/home/a/.local/share/klappe/entwuerfe/unbenannt-1.klappe",
                                    short: "~/.local/share/klappe/entwuerfe/unbenannt-1.klappe",
                                    url: "file:///home/a/.local/share/klappe/entwuerfe/unbenannt-1.klappe", draft: true, matches: false })

    Component {
        id: formComponent
        ProjectFolderForm {
            texts: de
            controller: fake
            title: "Wartburg"
            folder: tc.plain
        }
    }

    function init() {
        fake.calls = []
        fake.accept = true
        fake.status = ""
    }

    function make(props) {
        const form = createTemporaryObject(formComponent, tc, props || {})
        verify(form)
        return form
    }

    function test_it_shows_the_title_and_the_folder() {
        const form = make()

        compare(findChild(form, "projectTitle").text, "Wartburg")
        compare(findChild(form, "projectPath").text, "~/Filme/Wartburg.klappe")
        verify(!findChild(form, "projectDraft").visible)
        verify(!findChild(form, "projectFolderError").visible)
    }

    function test_rename_waits_for_a_new_title() {
        const form = make()
        const field = findChild(form, "projectTitle")
        const button = findChild(form, "projectRename")

        verify(!button.enabled)
        field.text = "  "
        verify(!button.enabled)
        field.text = "Wartburg 2"
        verify(button.enabled)

        button.clicked()
        compare(fake.calls, [["renameFolder", "Wartburg 2"]])
    }

    // A project called "Wartburg" in unbenannt-1.klappe has its title already: the folder
    // follows it all the same.
    function test_a_folder_that_does_not_fit_the_title_can_follow_it() {
        const form = make({ folder: tc.draft })
        const button = findChild(form, "projectRename")

        verify(button.enabled)
        findChild(form, "projectTitle").accepted()
        compare(fake.calls, [["renameFolder", "Wartburg"]])
        findChild(form, "projectTitle").text = " "
        verify(!button.enabled)
    }

    function test_enter_renames() {
        const form = make()
        const field = findChild(form, "projectTitle")

        field.text = "Neu"
        field.accepted()
        compare(fake.calls, [["renameFolder", "Neu"]])
    }

    function test_a_refusal_says_why_and_leaves_no_status() {
        const form = make()
        const field = findChild(form, "projectTitle")
        fake.accept = false

        field.text = "Neu"
        findChild(form, "projectRename").clicked()

        verify(findChild(form, "projectFolderError").visible)
        compare(findChild(form, "projectFolderError").text, "Zugriff verweigert")
        compare(fake.status, "")

        fake.accept = true
        form.moveTo("file:///home/a/Neu")
        verify(!findChild(form, "projectFolderError").visible)
        compare(fake.calls[1], ["moveFolder", "file:///home/a/Neu"])
    }

    function test_unapplied_text_is_dropped_when_the_title_follows() {
        const form = make()
        const field = findChild(form, "projectTitle")

        field.text = "Halbfertig"
        form.title = "Anders"
        compare(field.text, "Anders")
    }

    function test_a_draft_gets_its_hint() {
        const form = make({ folder: tc.draft })

        verify(findChild(form, "projectDraft").visible)
        compare(findChild(form, "projectDraft").text,
            "Entwurf im Programmordner. Verschiebe ihn an einen Ort, den du sicherst.")
    }

    function test_the_buttons_are_there_and_copy_takes_the_path() {
        const form = make()

        verify(findChild(form, "projectReveal"))
        verify(findChild(form, "projectMove"))
        findChild(form, "projectCopy").clicked()
        compare(findChild(form, "projectClipboard").selectedText, "/home/a/Filme/Wartburg.klappe")
    }

    Component { id: strangerComponent; Window { width: 100; height: 100 } }

    // Q1-19: the folder dialog is a window of its own; the window must be active again once it
    // closes, accepted or not. A window of ours stands for the dialog's (offscreen has none).
    // The name sorts it last: an opened dialog takes the focus of the tests after it.
    function test_window_is_active_after_the_move_dialog_data() {
        return [{ tag: "rejected", accept: false }, { tag: "accepted", accept: true }]
    }

    function test_window_is_active_after_the_move_dialog(data) {
        const form = make()
        const dialog = findChild(form, "moveDialog")

        dialog.open()
        tryCompare(dialog, "visible", true)
        const stranger = createTemporaryObject(strangerComponent, null)
        stranger.show()
        stranger.requestActivate()
        tryCompare(tc.Window.window, "active", false)
        stranger.close()
        if (data.accept) {
            dialog.accept()
        } else {
            dialog.reject()
        }
        tryCompare(dialog, "visible", false)
        tryCompare(tc.Window.window, "active", true)
    }
}
