import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData
import "ShotData.js" as ShotData
import "TrackData.js" as TrackData

// The shots of the plan, as storyboard tiles or as a table (D-05), over the whole height of the
// panel (D-71). The fields of the selected shot (ShotFields) take the list's place when a shot is
// picked from outside the table (tiles, timeline, script chip: `Controller.shotPicked`), when one
// is made (new, copy, version) or on request ("Felder", Ctrl+Enter on a row). Working inside the
// table (click, arrows, a cell's edit) never leaves it. "Zur Liste" or Esc in a field brings the
// list back, the shot still selected.
//
//  [Neuer Shot] [Kopieren] [Löschen] […]   (rare commands in the menu; the row wraps)
//  14 INT. LEUCHTTURM …                    the scene (D-49)
//  [Kacheln|Tabelle] [Schnitt|Drehreihenfolge]
//  ┌ tiles or table ─────────────────┐     with a shot open instead:
//  │                                 │     [Zur Liste]
//  └─────────────────────────────────┘     ┌ the fields ─┐
Item {
    id: panel

    required property var texts
    required property var controller
    property var shot: null
    /// The scene on view, { number, heading, locationName, synopsis }, or null (D-49).
    property var scene: null

    /// What the list shows: "tiles" or "table"; and in which order: "cut" or "shooting" (LH-72).
    property string view: "tiles"
    property string order: "cut"
    /// The table shows the long description as a second line under the selected shot (LH-112).
    property bool descriptionOpen: false
    signal viewPicked(string view)
    signal orderPicked(string order)

    readonly property var views: ["tiles", "table"]
    readonly property var orders: ["cut", "shooting"]

    // The shots in the chosen order, each with its lens as shown.
    readonly property var listed: {
        const rows = order === "shooting" ? ShotData.ofShooting(controller.shotsShootingJson) : ShotData.of(controller.shotsJson)
        return rows.map(s => Object.assign({}, s, { lens_label: ShotData.lensLabel(texts, s), image_url: imageUrl(s) }))
    }

    // The storyboard picture of a row as a URL (LH-74); empty for none.
    function imageUrl(row) {
        if (!row.image || typeof controller.projectFileUrl !== "function") {
            return ""
        }
        return controller.projectFileUrl(row.image)
    }

    // A new shot asks for its short name and description first (LH-110); the shot is made
    // with them on OK or Enter, and Esc makes none.
    function newShot() {
        keysWereInList = inList(panel.Window.window ? panel.Window.window.activeFocusItem : null)
        newShotDialog.ask()
    }

    /// The fields stand in place of the list; never without a shot.
    property bool fieldsOpen: false
    onShotChanged: {
        if (!shot) {
            fieldsOpen = false
        }
    }

    // The fields take the list's place. A keyboard that was in the list (rows or tiles) goes to the
    // card itself, not to an input: a stray key edits nothing. Elsewhere it stays.
    function openFields() {
        fieldsOpen = true
        if (shot && inList(panel.Window.window ? panel.Window.window.activeFocusItem : null)) {
            fields.focusCard()
        }
    }

    function inList(item) {
        for (let p = item; p; p = p.parent) {
            if (p === listArea) {
                return true
            }
        }
        return false
    }

    // The list takes the keyboard back, so a key does not reach the hidden fields.
    function showList() {
        fieldsOpen = false
        if (view === "table") {
            shotTable.focusRows()
            return
        }
        panel.forceActiveFocus()
    }

    // A row, tile or selection from outside is picked; `quiet` keeps the table's own picks in it.
    property bool quiet: false
    Connections {
        target: panel.controller
        ignoreUnknownSignals: true
        function onShotPicked(id) {
            if (!panel.quiet && panel.shot) {
                panel.openFields()
            }
        }
    }

    // A command of the palette that needs a dialog of this panel (ShotCommands): "new", "delete"
    // or "image", the last two only with a shot on view.
    function ask(what) {
        if (what === "new") {
            newShot()
            return
        }
        if (!shot) {
            return
        }
        if (what === "delete") {
            confirmDelete.open()
            return
        }
        openFields()
        fields.ask(what)
    }

    // Cameras of the plan (the timeline's camera tracks), for the camera chooser.
    readonly property var cameras: TrackData.of(controller.tracksJson).filter(t => t.kind === "camera")

    // Counts refused values; the fields' text bindings read it, so they snap back to the model.
    property int refused: 0

    // The keyboard was in the list when the new-shot dialog was asked for: when the dialog has
    // closed and given it back, it goes to the new shot's card (the rows are hidden by then).
    property bool keysWereInList: false

    // A new, copied or versioned shot is selected by the controller, not picked: its fields open.
    function madeOpens(made) {
        if (made && shot) {
            openFields()
        }
    }

    // A row was picked in the table: selected, the table stays.
    function pickInTable(id) {
        quiet = true
        controller.selectShot(id)
        quiet = false
    }

    // Sends one field of shot `id`; a refusal resets the fields.
    function send(id, field, value) {
        if (!controller.editShot(id, field, value)) {
            refused++
        }
    }

    readonly property var sizes: ChoiceData.of(controller.choicesJson).size
    readonly property var angles: ChoiceData.of(controller.choicesJson).angle
    readonly property var movements: ChoiceData.of(controller.choicesJson).movement

    // New, copy, version, renumber and delete a shot (LH-70, LH-76). "New" takes the camera selected in the plan, else
    // the selected shot's. Key S is "new"; deleting asks first.
    Flow {
        id: bar
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: Kirigami.Units.smallSpacing
        spacing: Kirigami.Units.smallSpacing

        KanteToolButton {
            objectName: "newShotButton"
            text: panel.texts.t("shot.new")
            onClicked: panel.newShot()
        }
        KanteToolButton {
            objectName: "openFields"
            enabled: panel.shot !== null && !panel.fieldsOpen
            text: panel.texts.t("shots.fields")
            onClicked: panel.openFields()
        }
        KanteToolButton {
            objectName: "copyShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.copy")
            onClicked: panel.madeOpens(panel.controller.copyShot(panel.shot.id))
        }
        KanteToolButton {
            objectName: "deleteShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.delete")
            onClicked: confirmDelete.open()
        }
        // The rare commands (D-49).
        KanteToolButton {
            id: moreButton
            objectName: "moreShotButton"
            display: QQC2.AbstractButton.IconOnly
            icon.name: "overflow-menu"
            text: panel.texts.t("shot.more")
            Accessible.name: text
            onClicked: moreMenu.popup(moreButton, 0, moreButton.height)
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
        }
    }

    QQC2.Menu {
        id: moreMenu
        objectName: "moreShotMenu"
        KantePopupSkin { popup: moreMenu }

        KanteMenuItem {
            objectName: "versionShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.version")
            onTriggered: panel.madeOpens(panel.controller.versionShot(panel.shot.id))
        }
        KanteMenuItem {
            objectName: "renumberShotsButton"
            text: panel.texts.t("shot.renumber")
            onTriggered: panel.controller.renumberShots()
        }
    }

    Shortcut {
        sequence: "S"
        enabled: panel.visible && panel.enabled && !!panel.controller.loaded
        onActivated: panel.newShot()
    }

    NewShotDialog {
        id: newShotDialog
        onMade: panel.madeOpens(true)
        onClosed: {
            if (panel.keysWereInList && panel.fieldsOpen) {
                Qt.callLater(fields.focusCard)
            }
            panel.keysWereInList = false
        }
        texts: panel.texts
        controller: panel.controller
        onRefused: panel.refused++
    }

    KanteDialog {
        id: confirmDelete
        objectName: "confirmDelete"

        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        size: KanteDialog.Size.Small
        destructive: true
        standardButtons: QQC2.Dialog.Ok | QQC2.Dialog.Cancel
        acceptText: panel.texts.t("remove.confirm")
        rejectText: panel.texts.t("form.cancel")
        title: panel.texts.t("shot.delete")
        onAccepted: panel.controller.deleteShot(panel.shot.id)

        QQC2.Label {
            width: parent ? parent.width : implicitWidth
            wrapMode: Text.WordWrap
            color: KanteStyle.textColor
            text: panel.shot ? panel.texts.t("shot.deleteAsk", { number: panel.shot.number }) : ""
        }
    }

    ColumnLayout {
        anchors.top: bar.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: Kirigami.Units.smallSpacing

        KanteToolButton {
            objectName: "backToList"
            visible: panel.fieldsOpen
            Layout.leftMargin: Kirigami.Units.smallSpacing
            text: panel.texts.t("shots.back")
            onClicked: panel.showList()
        }

        ShotSceneHead {
            objectName: "sceneHead"
            visible: panel.scene !== null && !panel.fieldsOpen
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            texts: panel.texts
            scene: panel.scene
        }

        // Wraps instead of widening the panel: the two switches need more than a narrow column.
        Flow {
            visible: !panel.fieldsOpen
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            spacing: Kirigami.Units.smallSpacing

            KanteSegmented {
                objectName: "viewSwitch"
                model: panel.views.map(v => panel.texts.t("shots.view." + v))
                currentIndex: Math.max(0, panel.views.indexOf(panel.view))
                onActivated: index => panel.viewPicked(panel.views[index])
            }
            KanteSegmented {
                objectName: "orderSwitch"
                model: panel.orders.map(o => panel.texts.t("export.order." + o))
                currentIndex: Math.max(0, panel.orders.indexOf(panel.order))
                onActivated: index => panel.orderPicked(panel.orders[index])
            }
        }

        // The list takes the rest of the panel (D-71), unless the fields of a shot stand in its place.
        Item {
            id: listArea
            visible: !panel.fieldsOpen
            Layout.fillWidth: true
            Layout.fillHeight: true

            ShotTiles {
                objectName: "shotTiles"
                anchors.fill: parent
                visible: panel.view === "tiles"
                texts: panel.texts
                shots: panel.listed
                controller: panel.controller
                selectedId: panel.shot ? panel.shot.id : ""
                onPicked: id => panel.controller.selectShot(id)
            }
            ShotTable {
                id: shotTable
                objectName: "shotTable"
                anchors.fill: parent
                visible: panel.view === "table"
                texts: panel.texts
                shots: panel.listed
                order: panel.order
                descriptionOpen: panel.descriptionOpen
                controller: panel.controller
                selectedId: panel.shot ? panel.shot.id : ""
                cameras: panel.cameras
                sizes: panel.sizes
                angles: panel.angles
                movements: panel.movements
                refused: panel.refused
                onPicked: id => panel.pickInTable(id)
                onOpenRequested: panel.openFields()
                onEdited: (id, field, value) => panel.send(id, field, value)
            }
        }

        ShotFields {
            id: fields
            visible: panel.fieldsOpen
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            texts: panel.texts
            controller: panel.controller
            shot: panel.shot
            onBackRequested: panel.showList()
        }
    }
}
