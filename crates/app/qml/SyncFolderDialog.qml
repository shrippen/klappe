import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "SyncData.js" as SyncData

// Picks the project's folder on the server (D-73) by browsing: the path on top, the folders
// below it, ".." one level up; a double click or Enter opens a folder, "New folder …" makes one
// (the project's title is the suggestion), "Choose this one" links the project to it.
//
//   Ordner auf dem Server wählen
//   /Filme
//   ..
//   Wartburg
//   Kurzfilme
//   [ Neuer Ordner … ]                          [ Abbrechen ] [ Diesen wählen ]
Item {
    id: picker

    required property var texts
    required property var controller
    implicitWidth: 0
    implicitHeight: 0
    /// The name offered for a new folder.
    property string suggestion: ""
    readonly property alias dialog: dialog

    /// The server folder on view, `""` for the top.
    property string path: ""
    /// What the controller listed last: `{ path, folders: [{ name, path }], failed }`; the
    /// folder on view is loading until it is the one asked for.
    readonly property var listing: SyncData.object(controller.syncFolders)
    readonly property bool loading: listing === null || listing.path !== path
    readonly property var folders: loading ? [] : listing.folders
    readonly property var names: folders.map(f => f.name)
    /// When a row was clicked last, to tell a double click (0 after one).
    property real lastClick: 0

    function open() {
        path = ""
        naming.visible = false
        dialog.open()
        show("")
    }

    // Looks into folder `target`.
    function show(target) {
        path = target
        controller.syncBrowse(target)
        folderList.currentIndex = 0
    }

    // Looks into the folder above the one on view.
    function up() {
        show(controller.syncParent(path))
    }

    function create() {
        const name = nameField.text.trim()
        if (name === "") {
            return
        }
        naming.visible = false
        path = controller.syncMakeFolder(path, name)
    }

    // Row 0 is ".." below the top; the rows after it are the folders.
    function openRow(index) {
        const above = path !== ""
        if (above && index === 0) {
            up()
            return
        }
        const folder = folders[index - (above ? 1 : 0)]
        if (folder !== undefined) {
            show(folder.path)
        }
    }

    // A click picks row `index`; a second one on it within the double click time opens it.
    // The list keeps the focus, so Enter opens the picked row.
    function clickRow(index) {
        const now = Date.now()
        const again = index === folderList.currentIndex && now - lastClick <= Qt.styleHints.mouseDoubleClickInterval
        folderList.currentIndex = index
        folderList.forceActiveFocus()
        lastClick = again ? 0 : now
        if (again) {
            openRow(index)
        }
    }

    KanteDialog {
        id: dialog
        objectName: "folderDialog"
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Medium
        title: picker.texts.t("sync.folderTitle")
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: picker.texts.t("sync.pick")
        acceptEnabled: picker.path !== "" && !picker.loading && picker.controller.syncState !== "busy"
        footerStart: [
            KanteButton {
                objectName: "newFolder"
                text: picker.texts.t("sync.newFolder")
                enabled: !picker.loading
                onClicked: {
                    nameField.text = picker.suggestion
                    naming.visible = true
                    nameField.forceActiveFocus()
                    nameField.selectAll()
                }
            }
        ]
        onAccepted: picker.controller.syncChoose(picker.path)

        ColumnLayout {
            width: parent ? parent.width : implicitWidth
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                objectName: "folderPath"
                Layout.fillWidth: true
                elide: Text.ElideMiddle
                font.bold: true
                text: picker.path === "" ? picker.texts.t("sync.top") : "/" + picker.path
            }

            KanteCallout {
                objectName: "folderError"
                Layout.fillWidth: true
                visible: picker.controller.syncMessage !== ""
                kind: KanteCallout.Kind.Danger
                text: picker.controller.syncMessage
            }

            ListView {
                id: folderList
                objectName: "folderList"
                Layout.fillWidth: true
                Layout.preferredHeight: Kirigami.Units.gridUnit * 14
                clip: true
                focus: true
                keyNavigationEnabled: true
                currentIndex: 0
                model: (picker.path !== "" ? [".."] : []).concat(picker.names)
                Keys.onReturnPressed: picker.openRow(currentIndex)
                Keys.onEnterPressed: picker.openRow(currentIndex)
                Keys.onBackPressed: {
                    if (picker.path !== "") {
                        picker.up()
                    }
                }
                QQC2.ScrollBar.vertical: QQC2.ScrollBar {}

                delegate: KanteListRow {
                    id: row
                    required property int index
                    required property string modelData
                    objectName: "folderRow"
                    width: ListView.view.width
                    text: modelData
                    selected: ListView.isCurrentItem
                    focusOnClick: false
                    Accessible.name: modelData === ".." ? picker.texts.t("sync.folderUpTip") : modelData
                    onClicked: picker.clickRow(row.index)
                }

                QQC2.Label {
                    objectName: "folderEmpty"
                    anchors.centerIn: parent
                    color: KanteStyle.mutedTextColor
                    visible: picker.loading || folderList.count === 0
                    text: picker.loading ? picker.texts.t("sync.loading") : picker.texts.t("sync.noSub")
                }
            }

            RowLayout {
                id: naming
                Layout.fillWidth: true
                visible: false
                spacing: Kirigami.Units.smallSpacing

                KanteTextField {
                    id: nameField
                    objectName: "newName"
                    Layout.fillWidth: true
                    Accessible.name: picker.texts.t("sync.newFolderName")
                    placeholderText: picker.texts.t("sync.newFolderName")
                    onAccepted: picker.create()
                }
                KanteButton {
                    objectName: "createFolder"
                    text: picker.texts.t("sync.create")
                    enabled: nameField.text.trim() !== ""
                    onClicked: picker.create()
                }
            }
        }
    }
}
