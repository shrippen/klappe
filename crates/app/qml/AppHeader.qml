import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData
import "KeyNames.js" as KeyNames

// D-02, D-03 (planung/DESIGN.md): the window's header. The mark, where we are (project ›
// scene › plan, the plan's name a menu), the menus, undo and redo, and the command palette.
// Without a project (D-07) only the mark stays: the start page has New and Open, and shows the status.
//
//  KLAPPE  Wartburg › Szene 12 › Plan A ▾    Datei ▾  Ausgeben ▾  Ansicht ▾  Hilfe ▾  ↶ ↷ ⌕
//
// Every command is one action: the menus, the buttons and the palette (Ctrl+K) run the same.
// The window does what needs its dialogs (the signals) and keeps what is on view (the toggles).
RowLayout {
    id: header

    required property var texts
    required property var controller
    /// The tool bar (PlanTools), for the palette: `names`, `keys`, `modes`, `modeKeys`, `tool`,
    /// `mode`, `enabled`.
    /// The selected shot as the shot list has it; null for none.
    property var shot: null
    property var tools: null
    /// While the backup question is open: what changes or replaces the project is locked.
    property bool locked: false
    property bool showScript: true
    property bool showShot: true
    property bool showTimeline: true
    property bool focused: false
    /// The modules of the bar (`{ id, name, icon }`) and the id of the open one (D-11).
    property var modules: []
    property string module: "stellprobe"
    /// Camera pictures in the plan (LH-113), long shot description in the table (LH-112).
    property bool showCameraViews: true
    property bool showShotDescription: false
    /// The screenplay's text shows the Fountain source (D-36), and its flowing text, not the pages.
    property bool showScriptSource: false
    property bool scriptFlow: true
    /// The order of the exported shot list: "cut" or "shooting" (LH-72).
    property string shotOrder: "cut"

    signal newRequested()
    signal openRequested()
    signal closeRequested()
    signal projectRequested()
    /// The open questions about the book are to be answered.
    signal bookRequested()
    signal backgroundRequested()
    /// A screenplay file is to be loaded: the window asks for it.
    signal scriptImportRequested()
    /// The title page form is asked for.
    signal titlePageRequested()
    /// The screenplay view sends what is typed (before a save).
    signal flushRequested()
    signal viewToggled(string area, bool shown)
    /// A module is asked for: its button, key or palette command (D-11, D-12).
    signal moduleRequested(string id)
    signal shotOrderPicked(string order)
    /// Zoom of the plan: "in", "out" or "fit".
    signal zoomRequested(string how)
    signal playRequested()
    signal speakRequested()
    /// The system has a speech voice.
    property bool speechAvailable: false
    /// The script is to show line `line` (-1: the scene's head), or the plan (DB-63).
    signal scriptRequested(int line)
    signal planRequested()
    /// An object without a height is selected (LH-93): its card takes the height.
    signal heightRequested()
    /// The plan menu's template files (LH-07): the window asks for the file.
    signal templateImportRequested()
    signal templateExportRequested()
    /// A command of the screenplay's versions: `"lock"` or `"compare"` (DB-40, DB-42).
    signal versionRequested(string what)
    /// A command of the shot area that needs its dialog: `"new"`, `"delete"` or `"image"`.
    signal shotRequested(string what)
    /// The sync button asks to settle conflicts, or to see the plan a run kept back (D-73).
    signal syncConflictsRequested()
    signal syncHeldRequested()

    readonly property var project: ProjectData.of(controller.projectJson)
    readonly property var scene: project.scenes.find(s => s.id === controller.sceneId) || null
    property alias commandPalette: palette
    /// The actions of the menus and buttons, in the order of the palette.
    readonly property var entries: cmds.entries
    // "Ctrl+Shift+Z" as the keyboard of the language names it.
    function keyName(sequence) {
        return KeyNames.name(texts, sequence)
    }

    // "Undo: Move (Ctrl+Z)": the step the button takes back or does again (LH-103); the plain
    // name while the step has no text of its own.
    function stepTip(tipKey, step, action) {
        const key = "step." + step
        if (!step || texts.map[key] === undefined) {
            return texts.t("tool.tip", { name: action.text, key: action.keys })
        }
        return texts.t(tipKey, { step: texts.t(key), key: action.keys })
    }

    spacing: Kirigami.Units.largeSpacing

    KanteHeading {
        text: header.texts.t("app.name").toUpperCase()
        level: 2
    }

    // The path gives way first: it elides before anything else is cut. The plan menu follows
    // right after it, the free room is behind.
    Kirigami.Heading {
        objectName: "path"
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        Layout.maximumWidth: implicitWidth
        visible: header.controller.loaded
        level: 4
        elide: Text.ElideRight
        color: KanteStyle.mutedTextColor
        text: header.pathText()
    }
    PlanMenu {
        id: planMenu
        objectName: "planMenu"
        Layout.minimumWidth: Kirigami.Units.gridUnit * 5
        Layout.maximumWidth: Kirigami.Units.gridUnit * 14
        visible: header.controller.loaded && header.module === "stellprobe"
        enabled: !header.locked && plans.length > 0
        texts: header.texts
        controller: header.controller
        locked: header.locked
        onTemplateImportRequested: header.templateImportRequested()
        onTemplateExportRequested: header.templateExportRequested()
    }

    Item { Layout.fillWidth: true }

    HeaderStatus {
        controller: header.controller
        texts: header.texts
    }

    SyncButton {
        texts: header.texts
        controller: header.controller
        onConflictsRequested: header.syncConflictsRequested()
        onHeldRequested: header.syncHeldRequested()
    }

    // Objects without a height (LH-93): the count, and a click goes on to the next.
    KanteButton {
        objectName: "missingHeights"
        visible: header.controller.loaded && header.controller.missingHeights > 0
        emphasis: KanteButton.Emphasis.Quiet
        size: KanteButton.Size.Small
        text: header.texts.t("height.missingHeader", { n: header.controller.missingHeights })
        onClicked: cmds.actHeights.trigger()
    }

    HeaderMenu {
        objectName: "fileMenu"
        visible: header.controller.loaded
        text: header.texts.t("menu.file")
        KanteMenuItem { objectName: "new"; action: cmds.actNew; iconRoom: true }
        KanteMenuItem { objectName: "open"; action: cmds.actOpen; iconRoom: true }
        QQC2.MenuSeparator { visible: header.controller.loaded }
        KanteMenuItem { objectName: "project"; action: cmds.actProject; iconRoom: true; visible: header.controller.loaded }
        KanteMenuItem { objectName: "save"; action: cmds.actSave; iconRoom: true; visible: header.controller.loaded }
        KanteMenuItem { objectName: "close"; action: cmds.actClose; iconRoom: true; visible: header.controller.loaded }
        QQC2.MenuSeparator { visible: header.controller.loaded }
        KanteMenuItem { objectName: "background"; action: cmds.actBackground; iconRoom: true; visible: header.controller.loaded }
        KanteMenuItem {
            objectName: "backgroundRemove"
            action: cmds.actBackgroundRemove
            iconRoom: true
            visible: header.controller.loaded && header.controller.hasBackground
        }
        QQC2.MenuSeparator { visible: header.controller.loaded }
        KanteMenuItem { objectName: "scriptImport"; action: cmds.actScriptImport; iconRoom: true; visible: header.controller.loaded }
        KanteMenuItem { objectName: "titlePage"; action: cmds.actTitlePage; iconRoom: true; visible: header.controller.loaded }
    }
    HeaderMenu {
        id: exportMenu
        objectName: "exportMenu"
        visible: header.controller.loaded
        text: header.texts.t("menu.export")
        KanteMenuItem { objectName: "pdf"; action: cmds.exportCommands.pdf; iconRoom: true }
        KanteMenuItem { objectName: "png"; action: cmds.exportCommands.png; iconRoom: true }
        KanteMenuItem { objectName: "svg"; action: cmds.exportCommands.svg; iconRoom: true }
        KanteMenuItem { objectName: "csv"; action: cmds.exportCommands.csv; iconRoom: true }
        KanteMenuItem { objectName: "ods"; action: cmds.exportCommands.ods; iconRoom: true }
        KanteMenuItem { objectName: "xlsx"; action: cmds.exportCommands.xlsx; iconRoom: true }
        KanteMenuItem { objectName: "frames"; action: cmds.exportCommands.frames; iconRoom: true }
        KanteMenuItem { objectName: "view3d"; action: cmds.exportCommands.view3d; iconRoom: true }
        KanteMenuItem { objectName: "camera"; action: cmds.exportCommands.camera; iconRoom: true }
        KanteMenuItem { objectName: "video"; action: cmds.exportCommands.video; iconRoom: true }
        KanteMenuItem { objectName: "videoCancel"; action: cmds.exportCommands.videoCancel; iconRoom: true; visible: header.controller.videoRunning === true }
        QQC2.MenuSeparator {}
        KanteMenuItem { objectName: "shotPages"; action: cmds.pageExports.shotPages; iconRoom: true }
        KanteMenuItem { objectName: "cameraPages"; action: cmds.pageExports.cameraPages; iconRoom: true }
        KanteMenuItem { objectName: "shotFiles"; action: cmds.pageExports.shotFiles; iconRoom: true }
        KanteMenuItem { objectName: "cameraFiles"; action: cmds.pageExports.cameraFiles; iconRoom: true }
        KanteMenuSection { objectName: "reportsSection"; text: header.texts.t("menu.reports") }
        // One entry for each report, behind the section's label.
        function reportsAt() {
            for (let i = 0; i < exportMenu.menu.count; i++) {
                if (exportMenu.menu.itemAt(i).objectName === "reportsSection") {
                    return i + 1
                }
            }
            return exportMenu.menu.count
        }
        Instantiator {
            model: cmds.reportCommands.list
            delegate: KanteMenuItem {
                required property int index
                required property var modelData
                objectName: "report" + modelData.id.charAt(0).toUpperCase() + modelData.id.slice(1)
                action: cmds.reportCommands.actions[index]
                iconRoom: true
            }
            onObjectAdded: (index, object) => exportMenu.menu.insertItem(exportMenu.reportsAt() + index, object)
            onObjectRemoved: (index, object) => exportMenu.menu.removeItem(object)
        }
        KanteMenuSection { text: header.texts.t("script.title") }
        KanteMenuItem { objectName: "scriptPdf"; action: cmds.actScriptPdf; iconRoom: true }
        KanteMenuItem { objectName: "scriptWord"; action: cmds.actScriptWord; iconRoom: true }
        KanteMenuItem { objectName: "treatmentPdf"; action: cmds.actTreatmentPdf; iconRoom: true }
        // One entry for each file format of the screenplay, behind the last one above.
        Instantiator {
            model: cmds.scriptFiles.formats
            delegate: KanteMenuItem {
                required property int index
                required property var modelData
                objectName: "script" + modelData.id.charAt(0).toUpperCase() + modelData.id.slice(1)
                action: cmds.scriptFiles.actions[index]
                iconRoom: true
            }
            onObjectAdded: (index, object) => exportMenu.menu.addItem(object)
            onObjectRemoved: (index, object) => exportMenu.menu.removeItem(object)
        }
    }
    HeaderMenu {
        id: viewMenu
        objectName: "viewMenu"
        visible: header.controller.loaded
        text: header.texts.t("menu.view")
        // The saved views (LH-119) come first: the section's label is item 0, the views follow it.
        KanteMenuSection { text: header.texts.t("menu.viewSaved"); rule: false }
        Instantiator {
            model: cmds.viewCommands.savedViews
            delegate: KanteMenuItem {
                required property var modelData
                objectName: "savedView." + modelData.id
                text: modelData.name
                enabled: !header.locked
                onTriggered: header.controller.applyView(modelData.id)
            }
            onObjectAdded: (index, object) => viewMenu.menu.insertItem(index + 1, object)
            onObjectRemoved: (index, object) => viewMenu.menu.removeItem(object)
        }
        KanteMenuItem { objectName: "saveView"; action: cmds.viewCommands.saveAction }
        KanteMenuItem { objectName: "removeView"; action: cmds.viewCommands.removeAction }
        KanteMenuSection { text: header.texts.t("menu.viewMode") }
        KanteMenuItem { objectName: "free"; action: cmds.freeCommands.freeAction }
        KanteMenuItem { objectName: "wallCut"; action: cmds.freeCommands.wallCutAction }
        KanteMenuItem { objectName: "through"; action: cmds.freeCommands.throughAction }
        KanteMenuItem { objectName: "heights"; action: cmds.actHeights }
        KanteMenuItem { objectName: "sketchClear"; action: cmds.viewCommands.clearAction }
        KanteMenuItem { objectName: "cameraViews"; action: cmds.shotViews.cameraViewsAction }
        KanteMenuItem { objectName: "shotDescription"; action: cmds.shotViews.descriptionAction }
        KanteMenuSection { text: header.texts.t("menu.viewAreas") }
        KanteMenuItem { objectName: "script"; action: cmds.actScript }
        KanteMenuItem { objectName: "shot"; action: cmds.actShot }
        KanteMenuItem { objectName: "timeline"; action: cmds.actTimeline }
        KanteMenuItem { objectName: "focus"; action: cmds.actFocus }
        KanteMenuItem { objectName: "scriptShow"; action: cmds.jumpCommands.scriptAction }
        KanteMenuItem { objectName: "planShow"; action: cmds.jumpCommands.planAction }
        KanteMenuSection { text: header.texts.t("script.title") }
        KanteMenuItem { objectName: "scriptSource"; action: cmds.scriptView.sourceAction }
        KanteMenuItem { objectName: "scriptLint"; action: cmds.scriptView.lintAction }
        KanteMenuItem { objectName: "scriptGoto"; action: cmds.scriptView.gotoAction }
        KanteMenuSection { text: header.texts.t("menu.viewZoom") }
        KanteMenuItem { objectName: "zoomIn"; action: cmds.zoom.inAction }
        KanteMenuItem { objectName: "zoomOut"; action: cmds.zoom.outAction }
        KanteMenuItem { objectName: "zoomFit"; action: cmds.zoom.fitAction }
        KanteMenuSection { text: header.texts.t("menu.viewOrder") }
        KanteMenuItem { objectName: "cut"; action: cmds.shotViews.cutAction }
        KanteMenuItem { objectName: "shooting"; action: cmds.shotViews.shootingAction }
    }
    HeaderMenu {
        objectName: "helpMenu"
        visible: header.controller.loaded
        text: header.texts.t("menu.help")
        KanteMenuItem { objectName: "keys"; action: cmds.help.keysAction }
    }

    KanteToolButton {
        objectName: "undo"
        visible: header.controller.loaded
        action: cmds.actUndo
        display: QQC2.AbstractButton.IconOnly
        QQC2.ToolTip.text: header.stepTip("undo.tip", header.controller.undoStep, cmds.actUndo)
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
    }
    KanteToolButton {
        objectName: "redo"
        visible: header.controller.loaded
        action: cmds.actRedo
        display: QQC2.AbstractButton.IconOnly
        QQC2.ToolTip.text: header.stepTip("redo.tip", header.controller.redoStep, cmds.actRedo)
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
    }
    KanteToolButton {
        objectName: "paletteButton"
        visible: header.controller.loaded
        action: cmds.actPalette
        display: QQC2.AbstractButton.IconOnly
        QQC2.ToolTip.text: header.texts.t("tool.tip", { name: cmds.actPalette.text, key: cmds.actPalette.keys })
        QQC2.ToolTip.visible: hovered
        QQC2.ToolTip.delay: Kirigami.Units.toolTipDelay
    }


    HeaderCommands {
        id: cmds
        texts: header.texts
        controller: header.controller
        keyName: header.keyName
        project: header.project
        shot: header.shot
        locked: header.locked
        showScript: header.showScript
        showShot: header.showShot
        showTimeline: header.showTimeline
        focused: header.focused
        modules: header.modules
        module: header.module
        showCameraViews: header.showCameraViews
        showShotDescription: header.showShotDescription
        showScriptSource: header.showScriptSource
        scriptFlow: header.scriptFlow
        shotOrder: header.shotOrder
        speechAvailable: header.speechAvailable
        helpCommands: header.commands.concat(header.actionCommands([cmds.actPalette]))
        onNewRequested: header.newRequested()
        onOpenRequested: header.openRequested()
        onCloseRequested: header.closeRequested()
        onProjectRequested: header.projectRequested()
        onBookRequested: header.bookRequested()
        onBackgroundRequested: header.backgroundRequested()
        onScriptImportRequested: header.scriptImportRequested()
        onTitlePageRequested: header.titlePageRequested()
        onFlushRequested: header.flushRequested()
        onViewToggled: (area, shown) => header.viewToggled(area, shown)
        onModuleRequested: id => header.moduleRequested(id)
        onShotOrderPicked: order => header.shotOrderPicked(order)
        onZoomRequested: how => header.zoomRequested(how)
        onPlayRequested: header.playRequested()
        onSpeakRequested: header.speakRequested()
        onScriptRequested: line => header.scriptRequested(line)
        onPlanRequested: header.planRequested()
        onHeightRequested: header.heightRequested()
        onVersionRequested: what => header.versionRequested(what)
        onShotRequested: what => header.shotRequested(what)
        onPaletteRequested: palette.open()
    }

    function pathText() {
        const scene = header.scene
        const sceneText = scene ? header.texts.t("app.scene", { number: scene.number }) + " · " + scene.heading : ""
        const path = [header.controller.title, sceneText].filter(t => t !== "").join(" › ")
        // Stellprobe goes on with the plan's menu.
        return header.module === "stellprobe" ? path + " ›" : path
    }

    // What the palette lists: the modes, the tools, the actions, the scenes, the plans. Each is
    // listed with the key it has anywhere else.
    readonly property var commands: [].concat(modeCommands(), toolCommands(), actionCommands(entries), cmds.viewCommands.palette(), cmds.objectCommands.kindCommands(),
                                              sceneCommands(), actionCommands(planMenu.actions), planCommands())

    function actionCommands(actions) {
        return actions.map(a => ({
            id: a.cmd,
            text: a.text,
            group: texts.t("palette.group." + a.group),
            keys: a.keys,
            enabled: a.enabled
        }))
    }

    function modeCommands() {
        if (!tools) {
            return []
        }
        return tools.modes.map((id, i) => ({
            id: "mode:" + id,
            text: texts.t("palette.mode", { name: texts.t("mode." + id) }),
            group: texts.t("palette.group.modes"),
            keys: tools.modeKeys[i],
            enabled: tools.enabled
        }))
    }

    function toolCommands() {
        if (!tools) {
            return []
        }
        return tools.names.map((name, i) => ({
            id: "tool:" + name,
            text: texts.t("tool." + name),
            group: texts.t("palette.group.tools"),
            keys: tools.keys[i],
            enabled: tools.enabled
        }))
    }

    function sceneCommands() {
        return project.scenes.map(s => ({
            id: "scene:" + s.id,
            text: texts.t("app.scene", { number: s.number }) + " · " + s.heading,
            group: texts.t("palette.group.scenes"),
            enabled: !locked && s.id !== controller.sceneId
        }))
    }

    function planCommands() {
        return project.plans.map(p => ({
            id: "plan:" + p.id,
            text: p.name,
            group: texts.t("palette.group.plans"),
            enabled: !locked && p.id !== project.plan
        }))
    }

    // The palette hands back the id; what it names is found again in the same places.
    function run(id) {
        const at = id.indexOf(":")
        const kind = at < 0 ? id : id.substring(0, at)
        const target = id.substring(at + 1)
        switch (kind) {
        case "mode":
            tools.mode = target
            return
        case "tool":
            tools.tool = target
            return
        case "kind":
            controller.changeSelected("kind", target)
            return
        case "scene":
            controller.selectScene(target)
            return
        case "plan":
            controller.selectPlan(target)
            return
        case "savedView":
            controller.applyView(target)
            return
        case "removeView":
            controller.removeView(target)
            return
        case "fade":
            controller.cycleFade(target)
            return
        }
        const action = entries.concat(planMenu.actions).find(a => a.cmd === id)
        if (action) {
            action.trigger()
        }
    }

    KanteCommandPalette {
        id: palette
        objectName: "palette"
        commands: header.commands
        placeholderText: header.texts.t("palette.placeholder")
        emptyText: header.texts.t("palette.empty")
        accessibleName: header.texts.t("palette.name")
        onTriggered: id => header.run(id)
    }
}
