import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// NF-06: the window's keys in one list, outside the palette (Help › Keyboard shortcuts, F1).
// It lists the palette's own commands that have a key, grouped and ordered as the palette
// groups them, so no key is written down a second time.
//
//  TASTENKÜRZEL
//  DATEI
//  Neu…                         [Strg+N]
//  Öffnen…                      [Strg+O]
//  WIEDERGABE
//  Abspielen oder Pause   [Leertaste / K]
//                              [Schließen]
KanteDialog {
    id: overview

    required property var texts
    /// The palette's commands, `{ id, text, group, keys }`; `keys` a string or a list.
    property var commands: []
    /// The commands with a key: the groups in the order they first appear, each in the order
    /// of `commands` (as the palette lists them).
    readonly property var entries: grouped(commands.filter(c => capsOf(c).length > 0))
    /// Headings and entries as one list: `{ header, text }` or `{ header: false, command }`.
    readonly property var rows: rowsOf(entries)

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Medium
    title: texts.t("help.keys")
    standardButtons: QQC2.Dialog.Close
    rejectText: texts.t("help.close")

    onOpened: list.forceActiveFocus()

    // One cap per string, as the palette shows them.
    function capsOf(command) {
        if (!command.keys) {
            return []
        }
        return typeof command.keys === "string" ? [command.keys] : Array.from(command.keys)
    }

    function grouped(list) {
        const order = []
        for (const c of list) {
            if (order.indexOf(c.group) < 0) {
                order.push(c.group)
            }
        }
        return [].concat(...order.map(g => list.filter(c => c.group === g)))
    }

    function rowsOf(list) {
        const out = []
        for (let i = 0; i < list.length; i++) {
            if (i === 0 || list[i].group !== list[i - 1].group) {
                out.push({ header: true, text: list[i].group })
            }
            out.push({ header: false, command: list[i] })
        }
        return out
    }

    ListView {
        id: list
        objectName: "keysList"
        width: parent ? parent.width : implicitWidth
        implicitHeight: Kirigami.Units.gridUnit * 26
        clip: true
        model: overview.rows
        keyNavigationEnabled: true
        Accessible.role: Accessible.List
        Accessible.name: overview.title
        QQC2.ScrollBar.vertical: QQC2.ScrollBar {}

        delegate: Item {
            id: row
            required property var modelData
            readonly property bool header: modelData.header
            readonly property var caps: header ? [] : overview.capsOf(modelData.command)

            width: ListView.view.width
            height: header ? KanteStyle.unit(26) : KanteStyle.heightMedium

            Accessible.role: header ? Accessible.Heading : Accessible.ListItem
            Accessible.name: header ? modelData.text : modelData.command.text + ", " + caps.join(" ")

            KanteSectionLabel {
                visible: row.header
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.bottomMargin: KanteStyle.unit(4)
                text: row.header ? row.modelData.text : ""
            }

            RowLayout {
                visible: !row.header
                anchors.fill: parent
                spacing: KanteStyle.unit(6)

                QQC2.Label {
                    Layout.fillWidth: true
                    text: row.header ? "" : row.modelData.command.text
                    color: KanteStyle.textColor
                    elide: Text.ElideRight
                    Accessible.ignored: true
                }
                Repeater {
                    model: row.caps
                    KanteKeycap {
                        required property string modelData
                        text: modelData
                    }
                }
            }
        }
    }
}
