import QtQuick
import QtTest
import "../../qml"

// SyncForm in the project dialog (D-73): signing in (Nextcloud, waiting, another server) when
// the project is not linked, and the account, folder and actions when it is.
TestCase {
    id: tc
    name: "SyncForm"
    width: 800
    height: 700
    when: windowShown
    visible: true

    FakeSyncController { id: fake }
    TestTexts { id: de; language: "de" }

    Component {
        id: formComponent
        SyncForm {
            texts: de
            controller: fake
            title: "Wartburg"
        }
    }

    function init() {
        fake.calls = []
        fake.syncAccount = ""
        fake.syncFolder = ""
        fake.syncLogin = ""
        fake.syncMessage = ""
        fake.syncState = ""
        fake.syncLast = 0
    }

    function make() {
        const form = createTemporaryObject(formComponent, tc)
        verify(form)
        return form
    }

    function test_not_linked_it_offers_the_login() {
        const form = make()

        verify(findChild(form, "syncSignIn").visible)
        verify(!findChild(form, "syncLinked").visible)
        verify(!findChild(form, "syncWaiting").visible)
        verify(!findChild(form, "syncOtherFields").visible)
        verify(!findChild(form, "syncNextcloud").enabled, "needs an address")
    }

    function test_nextcloud_login_hands_on_the_address() {
        const form = make()

        findChild(form, "syncAddress").text = " cloud.example "
        const button = findChild(form, "syncNextcloud")
        verify(button.enabled)
        button.clicked()

        compare(fake.calls, [["syncLoginNextcloud", "cloud.example"]])
    }

    function test_while_waiting_it_says_so_and_can_cancel() {
        const form = make()
        findChild(form, "syncAddress").text = "cloud.example"

        fake.syncLogin = "nextcloud"

        verify(findChild(form, "syncWaiting").visible)
        verify(!findChild(form, "syncNextcloud").enabled)
        verify(!findChild(form, "syncAddress").enabled)
        findChild(form, "syncCancel").clicked()
        compare(fake.calls, [["syncLoginCancel"]])
    }

    function test_another_server_opens_and_checks() {
        const form = make()

        findChild(form, "syncOther").clicked()
        verify(findChild(form, "syncOtherFields").visible)
        const connect = findChild(form, "syncConnect")
        verify(!connect.enabled)

        findChild(form, "syncServerAddress").text = "https://dav.example/files/anna/"
        findChild(form, "syncUser").text = "anna"
        const password = findChild(form, "syncPassword")
        password.text = "app-pass"
        compare(password.echoMode, TextInput.Password)
        verify(connect.enabled)
        connect.clicked()

        compare(fake.calls, [["syncLoginServer", "https://dav.example/files/anna/", "anna", "app-pass"]])
    }

    function test_the_typed_password_is_dropped_once_linked() {
        const form = make()
        findChild(form, "syncOther").clicked()
        findChild(form, "syncPassword").text = "app-pass"

        fake.syncAccount = "anna@cloud.example"

        compare(findChild(form, "syncPassword").text, "")
        verify(!form.otherOpen)
    }

    function test_a_failure_shows_its_reason() {
        const form = make()
        const error = findChild(form, "syncError")
        verify(!error.visible)

        fake.syncMessage = "Anmeldung abgelehnt."

        verify(error.visible)
        compare(error.text, "Anmeldung abgelehnt.")
    }

    function test_linked_it_shows_account_folder_and_last_run() {
        fake.syncAccount = "anna@cloud.example"
        fake.syncFolder = "Filme/Wartburg"
        const form = make()

        verify(findChild(form, "syncLinked").visible)
        verify(!findChild(form, "syncSignIn").visible)
        compare(findChild(form, "syncAccount").text, "anna@cloud.example")
        compare(findChild(form, "syncFolder").text, "/Filme/Wartburg")
        compare(findChild(form, "syncLast").text, "noch nicht")
        compare(findChild(form, "syncChange").text, "Ändern …")
    }

    function test_linked_without_a_folder_it_asks_for_one() {
        fake.syncAccount = "anna@cloud.example"
        const form = make()

        compare(findChild(form, "syncFolder").text, "Noch kein Ordner gewählt.")
        compare(findChild(form, "syncChange").text, "Ordner wählen …")
        verify(!findChild(form, "syncNow").enabled)
    }

    function test_sync_now_and_logout_call_the_controller() {
        fake.syncAccount = "anna@cloud.example"
        fake.syncFolder = "Wartburg"
        const form = make()

        findChild(form, "syncNow").clicked()
        findChild(form, "syncLogout").clicked()

        compare(fake.calls, [["syncNow"], ["syncLogout"]])
    }

    function test_changing_the_folder_opens_the_picker_on_the_top() {
        fake.syncAccount = "anna@cloud.example"
        fake.syncFolder = "Wartburg"
        const form = make()

        findChild(form, "syncChange").clicked()

        const picker = findChild(form, "folderPicker")
        tryVerify(() => picker.dialog.opened)
        compare(fake.calls, [["syncBrowse", ""]])
        picker.dialog.close()
    }

    function test_the_login_page_opens_in_the_browser() {
        const form = make()
        const opened = []
        form.openUrl = url => opened.push(url)
        fake.syncLogin = "nextcloud"

        fake.syncBrowserUrl("https://cloud.example/login/v2/flow/abc")

        compare(opened, ["https://cloud.example/login/v2/flow/abc"])
        fake.syncLogin = ""
    }

    function test_a_page_after_a_cancel_stays_closed() {
        const form = make()
        const opened = []
        form.openUrl = url => opened.push(url)
        fake.syncLogin = ""

        fake.syncBrowserUrl("https://cloud.example/login/v2/flow/abc")

        compare(opened, [])
        compare(form.loginUrl, "")
    }

    function test_only_https_pages_open() {
        const form = make()
        const opened = []
        form.openUrl = url => opened.push(url)
        fake.syncLogin = "nextcloud"

        fake.syncBrowserUrl("http://cloud.example/login")
        fake.syncBrowserUrl("file:///etc/passwd")
        fake.syncBrowserUrl("javascript:alert(1)")

        compare(opened, [])
        compare(form.loginUrl, "")
        fake.syncLogin = ""
    }

    function test_while_waiting_the_link_can_be_copied() {
        const form = make()
        form.openUrl = url => {}
        findChild(form, "syncAddress").text = "cloud.example"
        fake.syncLogin = "nextcloud"
        fake.syncBrowserUrl("https://cloud.example/login/v2/flow/abc")

        const link = findChild(form, "syncLink")
        verify(link.visible)
        compare(link.text, "https://cloud.example/login/v2/flow/abc")
        verify(findChild(form, "syncCopy").visible)

        fake.syncLogin = ""
        verify(!link.visible)
    }

    function test_the_folder_and_logout_are_grey_while_syncing() {
        fake.syncAccount = "anna@cloud.example"
        fake.syncFolder = "Wartburg"
        const form = make()

        verify(findChild(form, "syncChange").enabled)
        verify(findChild(form, "syncLogout").enabled)
        fake.syncState = "busy"

        verify(!findChild(form, "syncChange").enabled)
        verify(!findChild(form, "syncLogout").enabled)
    }
}
