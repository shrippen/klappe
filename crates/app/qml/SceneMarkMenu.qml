import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// K-43: the menu of a scene in the scene list: the strands it belongs to and its stamp, with the
// dialogs behind "New strand …", "Own text …" and "Manage strands …". Every choice is one undo
// step.
//
//  ┌ Stränge ▸ ─┬ ✓ Liebe            ┐
//  │ Stempel ▸  │   Erbe             │
//  │ Verwalten… │ ──────             │
//  └────────────┴ Neuer Strang …     ┘
Item {
    id: marks

    required property var texts
    required property var controller

    /// The scene asked about, a row of the project view (`{ id, stamp, strands }`).
    property var scene: null
    /// The menu or one of its dialogs is on screen.
    readonly property bool busy: menu.visible || form.visible || manage.visible

    readonly property var strands: ProjectData.of(controller.projectJson).strands ?? []
    readonly property string stamp: scene?.stamp ?? ""
    readonly property var suggestions: ["new", "shorten", "check", "done"].map(key => texts.t("stamp." + key))

    // Opens at `x`, `y` of `item` for `scene`.
    function openFor(scene, item, x, y) {
        marks.scene = scene
        menu.popup(item, x, y)
    }

    function has(strand) {
        return (scene?.strands ?? []).some(s => s.id === strand)
    }

    function edit(change) {
        return controller.editStrand(JSON.stringify(change))
    }

    function toggle(strand) {
        const change = { scene: scene.id, strand: strand }
        edit(has(strand) ? { RemoveSceneStrand: change } : { AddSceneStrand: change })
    }

    function setStamp(stamp) {
        return edit({ SetStamp: { scene: scene.id, stamp: stamp } })
    }

    // The dialog for the name of a new strand or the own text of a stamp.
    function ask(mode) {
        form.mode = mode
        field.text = mode === "stamp" ? marks.stamp : ""
        form.open()
    }

    QQC2.Menu {
        id: menu
        objectName: "sceneMarkMenu"

        KantePopupSkin { popup: menu }

        QQC2.Menu {
            id: strandMenu
            objectName: "strandMenu"
            title: marks.texts.t("strand.menu")

            KantePopupSkin { popup: strandMenu }
            Instantiator {
                model: marks.strands
                delegate: KanteMenuItem {
                    id: entry
                    required property var modelData
                    objectName: "strand." + modelData.id
                    text: modelData.name
                    checkable: true
                    checked: marks.has(modelData.id)
                    onTriggered: {
                        marks.toggle(modelData.id)
                        // The click has flipped the tick itself: it follows the scene again.
                        checked = Qt.binding(() => marks.has(modelData.id))
                    }
                    // The strand's colour before its name.
                    contentItem: RowLayout {
                        spacing: Kirigami.Units.smallSpacing * 2
                        Item {
                            Layout.preferredWidth: entry.indicator ? entry.indicator.width : 0
                        }
                        Rectangle {
                            objectName: "strandColour." + entry.modelData.id
                            implicitWidth: KanteStyle.unit(10)
                            implicitHeight: implicitWidth
                            color: KanteStyle.labelColor(entry.modelData.color)
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            text: entry.text
                            font: entry.font
                            color: entry.ink
                            elide: Text.ElideRight
                        }
                    }
                }
                onObjectAdded: (index, object) => strandMenu.insertItem(index, object)
                onObjectRemoved: (index, object) => strandMenu.removeItem(object)
            }
            QQC2.MenuSeparator {}
            KanteMenuItem {
                objectName: "strandNew"
                text: marks.texts.t("strand.new")
                onTriggered: marks.ask("strand")
            }
        }
        QQC2.Menu {
            id: stampMenu
            objectName: "stampMenu"
            title: marks.texts.t("stamp.menu")

            KantePopupSkin { popup: stampMenu }
            Instantiator {
                model: marks.suggestions
                delegate: KanteMenuItem {
                    required property string modelData
                    required property int index
                    objectName: "stamp." + index
                    text: modelData
                    checkable: true
                    checked: marks.stamp === modelData
                    onTriggered: {
                        marks.setStamp(modelData)
                        checked = Qt.binding(() => marks.stamp === modelData)
                    }
                }
                onObjectAdded: (index, object) => stampMenu.insertItem(index, object)
                onObjectRemoved: (index, object) => stampMenu.removeItem(object)
            }
            QQC2.MenuSeparator {}
            KanteMenuItem {
                objectName: "stampOwn"
                text: marks.texts.t("stamp.own")
                onTriggered: marks.ask("stamp")
            }
            KanteMenuItem {
                objectName: "stampNone"
                text: marks.texts.t("stamp.none")
                enabled: marks.stamp !== ""
                onTriggered: marks.setStamp("")
            }
        }
        KanteMenuItem {
            objectName: "strandManage"
            text: marks.texts.t("strand.manage")
            onTriggered: manage.open()
        }
    }

    FormDialog {
        id: form
        objectName: "markForm"

        // "strand" or "stamp".
        property string mode: "strand"
        readonly property bool stamping: mode === "stamp"

        texts: marks.texts
        controller: marks.controller
        title: marks.texts.t(stamping ? "stamp.field" : "strand.new")
        acceptText: marks.texts.t(stamping ? "stamp.set" : "strand.add")
        acceptEnabled: stamping || field.text.trim() !== ""
        onOpened: field.forceActiveFocus()
        submit: function () {
            return stamping ? marks.setStamp(field.text)
                            : marks.edit({ AddStrand: { name: field.text, scene: marks.scene.id } })
        }

        KanteTextField {
            id: field
            objectName: "markField"
            Layout.fillWidth: true
            placeholderText: marks.texts.t(form.stamping ? "stamp.field" : "strand.name")
            Accessible.name: placeholderText
            onAccepted: form.accept()
        }
    }

    StrandDialog {
        id: manage
        texts: marks.texts
        controller: marks.controller
        strands: marks.strands
    }
}
