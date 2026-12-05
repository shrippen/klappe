import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ChoiceData.js" as ChoiceData
import "ShotData.js" as ShotData
import "TrackData.js" as TrackData

// The shots of the plan, as storyboard tiles or as a table (D-05), and under them the selected
// shot: the camera view (LH-36) and its fields, edited in place (LH-71). Every change is one
// undo step; a field left unchanged edits nothing.
//
//  [Neuer Shot] [Kopieren] [Löschen] […]   (rare commands in the menu; the row wraps)
//  14 INT. LEUCHTTURM …                    the scene (D-49)
//  [Kacheln|Tabelle] [Schnitt|Drehreihenfolge]
//  ┌ tiles or table ─────────────────┐
//  └─────────────────────────────────┘
//  Shot 12.3: the fields first, then the picture, smaller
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
        return rows.map(s => Object.assign({}, s, { lens_label: lensLabel(s), image_url: imageUrl(s) }))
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
        newShotDialog.ask()
    }

    // A command of the palette that needs a dialog of this area (ShotCommands): "new", "delete"
    // or "image"; the last two only with a shot on view.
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
        if (what === "image") {
            imageDialog.open()
        }
    }

    // Cameras of the plan (the timeline's camera tracks), for the camera chooser.
    readonly property var cameras: TrackData.of(controller.tracksJson).filter(t => t.kind === "camera")

    // Figures of the plan, for the follow chooser.
    readonly property var figures: TrackData.of(controller.tracksJson).filter(t => t.kind === "figure")

    // The characters the 180° axis runs between: {a, b, own}, or null (LH-40).
    readonly property var axis: ChoiceData.of(controller.choicesJson).axis

    // Counts refused values; the fields' text bindings read it, so they snap back to the model.
    property int refused: 0

    // The shot's own lens as text; empty if it follows its camera.
    readonly property string ownLens: shot && shot.own_lens_mm !== null ? texts.num(shot.own_lens_mm, 1) : ""

    // The camera's marks state a lens: they give the shot's, a span for a zoom (LH-33).
    readonly property bool lensMarked: !!shot && shot.lens_from_marks
    readonly property string markedLens: shot ? lensLabel(shot) : ""

    // The lens of a shot at its start, a span for a zoom.
    function lensLabel(row) {
        if (row.lens_to_mm === null) {
            return texts.t("camera.lensValue", { lens: texts.num(row.lens_mm, 1) })
        }
        return texts.t("shot.lensSpan", { from: texts.num(row.lens_mm, 1), to: texts.num(row.lens_to_mm, 1) })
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
            objectName: "copyShotButton"
            enabled: panel.shot !== null
            text: panel.texts.t("shot.copy")
            onClicked: panel.controller.copyShot(panel.shot.id)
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
            onTriggered: panel.controller.versionShot(panel.shot.id)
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
        texts: panel.texts
        controller: panel.controller
        onRefused: panel.refused++
    }

    AppFileDialog {
        id: imageDialog
        returnTo: panel.Window.window
        objectName: "shotImageDialog"
        title: panel.texts.t("shot.imagePickTitle")
        nameFilters: [panel.texts.t("background.filter")]
        onAccepted: {
            if (panel.shot && !panel.controller.setShotImage(panel.shot.id, selectedFile.toString())) {
                panel.refused++
            }
        }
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

        ShotSceneHead {
            objectName: "sceneHead"
            Layout.fillWidth: true
            Layout.leftMargin: Kirigami.Units.smallSpacing
            Layout.rightMargin: Kirigami.Units.smallSpacing
            texts: panel.texts
            scene: panel.scene
        }

        // Wraps instead of widening the panel: the two switches need more than a narrow column.
        Flow {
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

        // The list takes what the details leave: about three tenths with a shot selected, so
        // the fields have room (D-49).
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: panel.height * 0.3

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
                onPicked: id => panel.controller.selectShot(id)
                onEdited: (id, field, value) => panel.send(id, field, value)
            }
        }

        KanteEmptyState {
            Layout.fillWidth: true
            Layout.margins: Kirigami.Units.largeSpacing
            visible: panel.shot === null
            title: panel.texts.t("toggle.shot")
            text: panel.texts.t("shot.none")
        }

        ShotCard {
            id: details
            objectName: "shotDetails"
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.fillHeight: true
            Layout.preferredHeight: panel.height * 0.7
            Layout.margins: Kirigami.Units.smallSpacing
            visible: panel.shot !== null
            texts: panel.texts
            controller: panel.controller
            shot: panel.shot
            refused: panel.refused
            cameras: panel.cameras
            figures: panel.figures
            axis: panel.axis
            sizes: panel.sizes
            angles: panel.angles
            movements: panel.movements
            ownLens: panel.ownLens
            lensMarked: panel.lensMarked
            markedLens: panel.markedLens
            onSent: (id, field, value) => panel.send(id, field, value)
            onTurnedDown: panel.refused++
            onImageRequested: imageDialog.open()
        }
    }
}
