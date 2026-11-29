import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The VFX of the selected shot (LH-124, D-55): what the effect is, and which points of the
// project's checklist the shot needs; a needed point can be ticked done. A shot without VFX
// shows the effect field and a button that opens the list; a shot with one shows the list.
// Every change goes to the controller and is one undo step.
//
//  VFX
//  [ Green screen, Glas wird digital ersetzt ]
//  [x] Clean Plate                     [x] Erledigt
//  [ ] Tracking-Marker
ColumnLayout {
    id: section

    required property var texts
    required property var controller
    /// The shot row (`shotsJson`): `id`, `vfx_effect`, `vfx_needs`, `vfx_done`; null for none.
    property var shot: null
    /// The project's checklist, `[{ id, name }]` (`projectJson.vfx`).
    property var points: []
    /// Counts refused values; the field's text binding reads it, so it snaps back to the model.
    property int refused: 0

    /// The user opened the list of a shot that has no VFX yet.
    property bool opened: false

    readonly property string effect: shot && shot.vfx_effect ? shot.vfx_effect : ""
    readonly property var needs: shot && shot.vfx_needs ? shot.vfx_needs : []
    readonly property var done: shot && shot.vfx_done ? shot.vfx_done : []
    readonly property bool hasVfx: effect !== "" || needs.length > 0
    readonly property bool listed: hasVfx || opened

    /// The field left with a text other than the shot's.
    signal effectEdited(string text)
    /// A change was refused.
    signal turnedDown()

    readonly property string shotId: shot ? shot.id : ""

    // Another shot starts compact; a refresh of the same one does not close the list.
    onShotIdChanged: opened = false

    // The rows follow the list in place: a new list (every project change makes one) or a shot
    // that turns "listed" on must not rebuild rows, or a click on a switch that made the
    // effect field lose the keyboard is lost with its switch.
    ListModel { id: rows }

    function follow() {
        const wanted = listed ? points : []
        for (let i = rows.count - 1; i >= 0; i--) {
            if (!wanted.some(p => p.id === rows.get(i).pid)) {
                rows.remove(i)
            }
        }
        wanted.forEach((p, i) => {
            if (i < rows.count && rows.get(i).pid === p.id) {
                rows.setProperty(i, "label", p.name)
                return
            }
            rows.insert(i, { pid: p.id, label: p.name })
        })
    }

    onPointsChanged: follow()
    onListedChanged: follow()
    Component.onCompleted: follow()

    function need(point, on) {
        opened = true
        if (!controller.setVfxNeed(shot.id, point, on)) {
            turnedDown()
        }
    }

    function tick(point, on) {
        if (!controller.setVfxDone(shot.id, point, on)) {
            turnedDown()
        }
    }

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("field.vfx") }

    KanteTextField {
        objectName: "vfxEffectField"
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        Accessible.name: section.texts.t("field.effect")
        placeholderText: section.texts.t("field.effect")
        text: { section.refused; return section.effect }
        onEditingFinished: {
            if (text !== section.effect) {
                section.effectEdited(text)
            }
        }
    }

    KanteToolButton {
        objectName: "vfxToggle"
        visible: !section.hasVfx
        text: section.texts.t(section.opened ? "vfx.hide" : "vfx.show")
        onClicked: section.opened = !section.opened
    }

    Repeater {
        model: rows
        delegate: RowLayout {
            id: row

            required property string pid
            required property string label
            readonly property bool needed: section.needs.includes(pid)

            objectName: "vfxPoint_" + pid
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            KanteSwitch {
                objectName: "vfxNeed"
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                text: row.label
                checked: row.needed
                onToggled: {
                    section.need(row.pid, checked)
                    // The switch flipped itself, which dropped the binding to the shot.
                    checked = Qt.binding(() => row.needed)
                }
            }
            QQC2.CheckBox {
                id: doneBox
                objectName: "vfxDone"
                visible: row.needed
                text: section.texts.t("vfx.done")
                Accessible.name: section.texts.t("vfx.done") + ": " + row.label
                checked: section.done.includes(row.pid)
                onToggled: {
                    section.tick(row.pid, checked)
                    checked = Qt.binding(() => section.done.includes(row.pid))
                }

                KanteCheckSkin {
                    control: doneBox
                    shape: KanteCheckSkin.Shape.Box
                }
            }
        }
    }
}
