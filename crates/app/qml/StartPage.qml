import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// Shown while no project is open (LH-01, D-07): the projects opened last as tiles with a
// preview of their first plan, a blank plan as the first tile, the example as the last, and the
// two ways to start another.
// Arrow keys move between the tiles, Enter opens one; a project whose folder is gone is dimmed
// and can be taken off the list. The first tile has the keyboard focus whenever the page shows.
// A right click, the menu key or Shift+F10 on a project tile opens its menu: rename, remove from
// the list, archive (a ZIP beside the folder, the folder to the trash), move to the trash. The
// blank and example tiles have none: they are no project of the list (the example copy is made
// again when it is missing).
Item {
    id: start

    required property var texts
    required property var controller

    signal newRequested()
    signal openRequested()
    signal recentRequested(string path)
    signal blankRequested()
    signal exampleRequested()
    signal forgetRequested(string path)

    /// `[{ path, shortPath, name, state, scenes, modifiedS, preview }]`, state: loading, ready,
    /// missing, unconverted, unreadable. `shortPath` is the path with `~` for the home folder (the tooltip).
    /// `preview` is a `file://` URL, or empty.
    readonly property var recent: controller.recentJson ? JSON.parse(controller.recentJson) : []

    readonly property string stateMissing: "missing"
    readonly property string stateUnreadable: "unreadable"
    readonly property string stateUnconverted: "unconverted" // old format: opening converts it
    readonly property string stateBlank: "blank" // the first row: no project yet, a new one
    readonly property string stateExample: "example" // the last row: no project, the example
    readonly property real stageAspect: 1.414 // an A4 sheet, what the preview is drawn on
    readonly property real tileWidth: KanteStyle.unit(240)
    // Under the stage: the tile's own caption, then the subtitle and the remove button.
    readonly property real captionHeight: KanteStyle.unit(34)
    readonly property real belowTile: KanteStyle.unit(56) + Kirigami.Units.largeSpacing

    // Rows are updated in place while the previews arrive, so the tiles and the focus stay. The
    // first row is the blank tile, the last the example tile.
    ListModel { id: rows }

    function row(entry) {
        return {
            path: entry.path,
            shortPath: entry.shortPath || entry.path,
            name: entry.name,
            state: entry.state,
            scenes: entry.scenes || 0,
            modifiedS: entry.modifiedS || 0,
            preview: entry.preview || ""
        }
    }

    function sync() {
        const same = recent.length + 2 === rows.count
            && recent.every((entry, i) => rows.get(i + 1).path === entry.path)
        if (same) {
            recent.forEach((entry, i) => rows.set(i + 1, row(entry)))
            return
        }

        rows.clear()
        rows.append(row({ path: "", name: "", state: stateBlank }))
        recent.forEach(entry => rows.append(row(entry)))
        rows.append(row({ path: "", name: "", state: stateExample }))
    }

    // The page may show after its tiles were made (a project is closed, the window opens).
    function focusFirst() {
        if (!visible || grid.count === 0) {
            return
        }
        if (grid.currentIndex < 0) {
            grid.currentIndex = 0
        }
        grid.currentItem.focusTile()
    }

    onVisibleChanged: focusFirst()

    function subtitle(state, scenes, modifiedS) {
        if (state === stateMissing) {
            return texts.t("start.missing")
        }
        if (state === stateUnreadable) {
            return texts.t("start.unreadable")
        }
        if (state === stateUnconverted) {
            return texts.t("start.unconverted")
        }
        if (state !== "ready") {
            return ""
        }

        const count = scenes === 1 ? texts.t("start.scene1") : texts.t("start.scenes", { count: scenes })
        if (modifiedS === 0) {
            return count
        }

        const date = new Date(modifiedS * 1000).toLocaleDateString(Qt.locale(), Locale.ShortFormat)
        return count + " · " + date
    }

    // The menu of a project tile (a copy of its path, name and state: the tile may go).
    function openMenu(cell, anchor, x, y) {
        if (cell.isFixed) {
            return
        }
        menu.target = { path: cell.path, name: cell.name, state: cell.state }
        menu.popup(anchor, x, y)
    }

    onRecentChanged: sync()
    Component.onCompleted: sync()

    QQC2.Menu {
        id: menu
        objectName: "tileMenu"

        // The tile the menu is for: { path, name, state }.
        property var target: ({ path: "", name: "", state: "" })

        KantePopupSkin { popup: menu }

        KanteMenuItem {
            objectName: "renameItem"
            text: start.texts.t("start.rename")
            iconRoom: true
            enabled: menu.target.state === "ready"
            onTriggered: tileDialog.show("rename", menu.target)
        }
        KanteMenuItem {
            objectName: "forgetItem"
            text: start.texts.t("start.forget")
            iconRoom: true
            onTriggered: start.forgetRequested(menu.target.path)
        }
        QQC2.MenuSeparator {}
        KanteMenuItem {
            objectName: "archiveItem"
            text: start.texts.t("start.archive")
            iconRoom: true
            enabled: menu.target.state !== start.stateMissing
            onTriggered: tileDialog.show("archive", menu.target)
        }
        KanteMenuItem {
            objectName: "trashItem"
            text: start.texts.t("start.trash")
            iconRoom: true
            destructive: true
            enabled: menu.target.state !== start.stateMissing
            onTriggered: tileDialog.show("trash", menu.target)
        }
    }

    TileDialog {
        id: tileDialog
        objectName: "tileDialog"
        texts: start.texts
        controller: start.controller
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Kirigami.Units.largeSpacing
        spacing: Kirigami.Units.largeSpacing

        RowLayout {
            Layout.fillWidth: true
            spacing: Kirigami.Units.smallSpacing

            KanteHeading {
                Layout.fillWidth: true
                text: start.texts.t("start.title")
                level: 2
            }
            KanteButton {
                objectName: "newButton"
                emphasis: KanteButton.Emphasis.Primary
                text: start.texts.t("start.new")
                onClicked: start.newRequested()
            }
            KanteButton {
                objectName: "openButton"
                text: start.texts.t("start.open")
                onClicked: start.openRequested()
            }
        }

        // What went wrong opening a project (or the example), whole: the header's line is short.
        KanteCallout {
            objectName: "status"
            Layout.fillWidth: true
            visible: text !== ""
            kind: KanteCallout.Kind.Danger
            text: start.controller.status
        }

        QQC2.Label {
            objectName: "noRecent"
            Layout.fillWidth: true
            visible: start.recent.length === 0
            color: KanteStyle.mutedTextColor
            text: start.texts.t("start.noRecent")
        }

        GridView {
            id: grid
            objectName: "tiles"
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: rows
            cellWidth: start.tileWidth + Kirigami.Units.largeSpacing
            cellHeight: start.tileWidth / start.stageAspect + start.captionHeight + start.belowTile
            keyNavigationEnabled: true
            keyNavigationWraps: false

            Keys.onDeletePressed: {
                if (currentItem && currentItem.missing) {
                    start.forgetRequested(currentItem.path)
                }
            }

            delegate: Item {
                id: cell

                required property int index
                required property string path
                required property string shortPath
                required property string name
                required property string state
                required property int scenes
                required property real modifiedS
                required property string preview

                readonly property bool isBlank: state === start.stateBlank
                readonly property bool isExample: state === start.stateExample
                readonly property bool isFixed: isBlank || isExample
                readonly property bool missing: state === start.stateMissing
                readonly property bool broken: missing || state === start.stateUnreadable

                width: grid.cellWidth
                height: grid.cellHeight

                function focusTile() {
                    if (GridView.isCurrentItem && start.visible) {
                        tile.forceActiveFocus()
                    }
                }

                GridView.onIsCurrentItemChanged: focusTile()
                Component.onCompleted: focusTile()

                ColumnLayout {
                    x: 0
                    y: 0
                    width: start.tileWidth
                    spacing: Kirigami.Units.smallSpacing

                    KanteTile {
                        id: tile
                        objectName: cell.isBlank ? "blank" : cell.isExample ? "example" : "recent"
                        implicitWidth: start.tileWidth
                        Layout.preferredWidth: start.tileWidth
                        stageAspect: start.stageAspect
                        name: cell.isBlank ? start.texts.t("start.blank")
                            : cell.isExample ? start.texts.t("start.example") : cell.name
                        tier: cell.broken ? KanteTile.Tier.Check : KanteTile.Tier.Good
                        stale: cell.missing
                        source: cell.preview
                        sourceSize: Qt.size(start.tileWidth * 2, start.tileWidth * 2 / start.stageAspect)
                        QQC2.ToolTip.text: cell.shortPath
                        QQC2.ToolTip.visible: tipHover.hovered && cell.shortPath !== ""
                        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
                        onClicked: {
                            if (cell.isBlank) {
                                start.blankRequested()
                                return
                            }
                            if (cell.isExample) {
                                start.exampleRequested()
                                return
                            }
                            if (!cell.missing) {
                                start.recentRequested(cell.path)
                            }
                        }
                        onActiveFocusChanged: {
                            if (activeFocus) {
                                grid.currentIndex = cell.index
                            }
                        }

                        // Menu key and Shift+F10 open the menu in the tile's middle.
                        Keys.onMenuPressed: start.openMenu(cell, tile, tile.width / 2, tile.height / 2)
                        Keys.onPressed: event => {
                            const shiftF10 = event.key === Qt.Key_F10 && (event.modifiers & Qt.ShiftModifier)
                            if (!shiftF10) {
                                return
                            }
                            event.accepted = true
                            start.openMenu(cell, tile, tile.width / 2, tile.height / 2)
                        }
                        TapHandler {
                            acceptedButtons: Qt.RightButton
                            onTapped: eventPoint => {
                                tile.forceActiveFocus()
                                start.openMenu(cell, tile, eventPoint.position.x, eventPoint.position.y)
                            }
                        }

                        // The blank and example tiles have no preview: the tile's own placeholder shows.
                        HoverHandler { id: tipHover }
                    }
                    QQC2.Label {
                        objectName: "recentSub"
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                        color: KanteStyle.mutedTextColor
                        text: start.subtitle(cell.state, cell.scenes, cell.modifiedS)
                    }
                    KanteButton {
                        objectName: "forgetButton"
                        visible: cell.missing
                        text: start.texts.t("start.forget")
                        onClicked: start.forgetRequested(cell.path)
                    }
                }
            }
        }
    }
}
