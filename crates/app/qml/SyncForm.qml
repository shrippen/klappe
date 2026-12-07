import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The project's sync with a server (D-73) in the project dialog's settings: the account, the
// folder on the server and the actions. A project that is not linked signs in with Nextcloud
// (in the browser, the form waits meanwhile) or with another WebDAV server's address, user and
// app password; a linked one shows what it syncs with. The password is typed here, goes to the
// controller and is cleared; it stays in no property.
//
//   Abgleich
//   Adresse deiner Nextcloud  [ cloud.example            ] [ Mit Nextcloud anmelden ]
//   ▸ Anderer WebDAV-Server
//
//   Abgleich                                  (linked)
//   Konto                    anna@cloud.example
//   Ordner auf dem Server    /Filme/Wartburg   [ Ändern … ]
//   Zuletzt abgeglichen      14:32
//   [ Jetzt abgleichen ] [ Abmelden ]
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// The project's title: the first suggestion for a new server folder.
    property string title: ""

    readonly property bool linked: controller.syncAccount !== ""
    readonly property bool waiting: controller.syncLogin === "nextcloud"
    readonly property bool checking: controller.syncLogin === "server"
    readonly property string last: controller.syncLast > 0
        ? new Date(controller.syncLast).toLocaleString(Qt.locale(), Locale.ShortFormat)
        : texts.t("sync.never")

    // The other server's fields open on their own.
    property bool otherOpen: false

    /// Opens a page in the browser; a test puts its own here.
    property var openUrl: Qt.openUrlExternally
    /// Nextcloud's login page while the form waits, for the person to copy if no browser opens.
    property string loginUrl: ""

    // Only a page over https is opened, the address came from a server; and only while the
    // login waits: one cancelled meanwhile opens nothing.
    function openLogin(url) {
        if (!waiting || !/^https:\/\//.test(url)) {
            return
        }
        loginUrl = url
        openUrl(url)
    }

    function copyLink() {
        clipboard.text = loginUrl
        clipboard.selectAll()
        clipboard.copy()
    }

    onWaitingChanged: {
        if (!waiting) {
            loginUrl = ""
        }
    }

    Connections {
        target: form.controller
        function onSyncBrowserUrl(url) {
            form.openLogin(url)
        }
    }

    function startNextcloud() {
        if (addressField.text.trim() === "" || waiting) {
            return
        }
        controller.syncLoginNextcloud(addressField.text.trim())
    }

    function startServer() {
        if (serverAddress.text.trim() === "" || userField.text.trim() === "" || passwordField.text === "" || checking) {
            return
        }
        controller.syncLoginServer(serverAddress.text.trim(), userField.text.trim(), passwordField.text)
    }

    // What was typed is dropped once the account is kept: the password goes no further.
    onLinkedChanged: {
        passwordField.text = ""
        userField.text = ""
        serverAddress.text = ""
        addressField.text = ""
        otherOpen = false
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: form.texts.t("sync.title") }

    // Not linked: sign in.
    ColumnLayout {
        objectName: "syncSignIn"
        Layout.fillWidth: true
        visible: !form.linked
        spacing: Kirigami.Units.smallSpacing

        KanteSectionLabel { text: form.texts.t("sync.address") }
        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteTextField {
                id: addressField
                objectName: "syncAddress"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                enabled: !form.waiting
                placeholderText: form.texts.t("sync.addressPlaceholder")
                Accessible.name: form.texts.t("sync.address")
                onAccepted: form.startNextcloud()
            }
            KanteButton {
                objectName: "syncNextcloud"
                emphasis: KanteButton.Emphasis.Primary
                text: form.texts.t("sync.loginNextcloud")
                enabled: addressField.text.trim() !== "" && !form.waiting
                onClicked: form.startNextcloud()
            }
        }
        RowLayout {
            objectName: "syncWaiting"
            Layout.fillWidth: true
            visible: form.waiting
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: form.texts.t("sync.waiting")
            }
            KanteButton {
                objectName: "syncCancel"
                text: form.texts.t("sync.cancel")
                onClicked: form.controller.syncLoginCancel()
            }
        }

        RowLayout {
            objectName: "syncLinkRow"
            Layout.fillWidth: true
            visible: form.waiting && form.loginUrl !== ""
            spacing: Kirigami.Units.smallSpacing

            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0

                QQC2.Label {
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    color: KanteStyle.mutedTextColor
                    text: form.texts.t("sync.link")
                }
                // Readable and selectable, for a person without a browser at hand.
                KanteTextField {
                    objectName: "syncLink"
                    Layout.fillWidth: true
                    readOnly: true
                    text: form.loginUrl
                    visible: form.waiting && form.loginUrl !== ""
                    Accessible.name: form.texts.t("sync.link")
                }
            }
            KanteButton {
                objectName: "syncCopy"
                text: form.texts.t("sync.copy")
                onClicked: form.copyLink()
            }
        }

        KanteButton {
            objectName: "syncOther"
            emphasis: KanteButton.Emphasis.Quiet
            size: KanteButton.Size.Small
            text: (form.otherOpen ? "▾ " : "▸ ") + form.texts.t("sync.otherServer")
            onClicked: form.otherOpen = !form.otherOpen
        }
        ColumnLayout {
            objectName: "syncOtherFields"
            Layout.fillWidth: true
            visible: form.otherOpen
            spacing: Kirigami.Units.smallSpacing

            KanteSectionLabel { text: form.texts.t("sync.serverAddress") }
            KanteTextField {
                id: serverAddress
                objectName: "syncServerAddress"
                Layout.fillWidth: true
                Accessible.name: form.texts.t("sync.serverAddress")
            }
            KanteSectionLabel { text: form.texts.t("sync.user") }
            KanteTextField {
                id: userField
                objectName: "syncUser"
                Layout.fillWidth: true
                Accessible.name: form.texts.t("sync.user")
            }
            KanteSectionLabel { text: form.texts.t("sync.appPassword") }
            KanteTextField {
                id: passwordField
                objectName: "syncPassword"
                Layout.fillWidth: true
                echoMode: TextInput.Password
                Accessible.name: form.texts.t("sync.appPassword")
                onAccepted: form.startServer()
            }
            KanteButton {
                objectName: "syncConnect"
                busy: form.checking
                text: form.checking ? form.texts.t("sync.checking") : form.texts.t("sync.connect")
                enabled: !form.checking && serverAddress.text.trim() !== "" && userField.text.trim() !== "" && passwordField.text !== ""
                onClicked: form.startServer()
            }
        }
    }

    // Linked: what it syncs with.
    GridLayout {
        objectName: "syncLinked"
        Layout.fillWidth: true
        visible: form.linked
        columns: 2
        columnSpacing: Kirigami.Units.largeSpacing
        rowSpacing: Kirigami.Units.smallSpacing

        QQC2.Label { text: form.texts.t("sync.account"); color: KanteStyle.mutedTextColor }
        QQC2.Label {
            objectName: "syncAccount"
            Layout.fillWidth: true
            elide: Text.ElideRight
            text: form.controller.syncAccount
        }

        QQC2.Label { text: form.texts.t("sync.folder"); color: KanteStyle.mutedTextColor }
        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "syncFolder"
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                text: form.controller.syncFolder !== "" ? "/" + form.controller.syncFolder : form.texts.t("sync.noFolder")
            }
            KanteButton {
                objectName: "syncChange"
                enabled: form.controller.syncState !== "busy"
                text: form.controller.syncFolder !== "" ? form.texts.t("sync.change") : form.texts.t("sync.chooseFolder")
                onClicked: picker.open()
            }
        }

        QQC2.Label { text: form.texts.t("sync.last"); color: KanteStyle.mutedTextColor }
        QQC2.Label { objectName: "syncLast"; text: form.last }
    }
    Flow {
        objectName: "syncActions"
        Layout.fillWidth: true
        visible: form.linked
        spacing: Kirigami.Units.smallSpacing

        KanteButton {
            objectName: "syncNow"
            text: form.texts.t("sync.now")
            enabled: form.controller.syncFolder !== "" && form.controller.syncState !== "busy"
            onClicked: form.controller.syncNow()
        }
        KanteButton {
            objectName: "syncLogout"
            enabled: form.controller.syncState !== "busy"
            text: form.texts.t("sync.logout")
            onClicked: form.controller.syncLogout()
        }
    }
    QQC2.Label {
        Layout.fillWidth: true
        visible: form.linked
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: form.texts.t("sync.logoutHint")
    }

    KanteCallout {
        objectName: "syncError"
        Layout.fillWidth: true
        visible: form.controller.syncMessage !== "" && !picker.dialog.visible
        kind: KanteCallout.Kind.Danger
        text: form.controller.syncMessage
    }

    // The clipboard has no QML object; a hidden field copies.
    TextInput {
        id: clipboard
        visible: false
    }

    SyncFolderDialog {
        id: picker
        objectName: "folderPicker"
        texts: form.texts
        controller: form.controller
        Layout.preferredHeight: 0
        suggestion: form.title
    }
}
