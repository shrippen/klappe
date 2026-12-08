import QtQuick

// The commands of the window's header (AppHeader): every action of the menus, buttons and palette,
// the groups of commands in their files and the dialogs they open. `entries` lists them in the
// order of the palette. AppHeader reads them through the aliases and does what the signals ask.
// Not shown; the header gives it what it shows (`shot`, `showScript`, …).
Item {
    id: root
    visible: false

    required property var texts
    required property var controller
    /// The header's `keyName`: a sequence as the keyboard of the language names it.
    required property var keyName
    /// `ProjectData.of(controller.projectJson)`.
    property var project: ({})
    /// The selected shot as the shot list has it; null for none.
    property var shot: null
    /// While the backup question is open: what changes or replaces the project is locked.
    property bool locked: false
    property bool showScript: true
    property bool showShot: true
    property bool showTimeline: true
    /// The focus key's state (D-71): the columns and the timeline are hidden.
    property bool focused: false
    /// The modules of the bar (`{ id, name, icon }`) and the id of the open one (D-11).
    property var modules: []
    property string module: "stellprobe"
    property bool showCameraViews: true
    property bool showShotDescription: false
    property bool showScriptSource: false
    property bool scriptFlow: true
    property string shotOrder: "cut"
    property bool speechAvailable: false
    /// What F1 lists: the commands of the palette and the palette's own.
    property var helpCommands: []

    signal newRequested()
    signal openRequested()
    signal closeRequested()
    signal projectRequested()
    signal bookRequested()
    signal backgroundRequested()
    signal scriptImportRequested()
    signal titlePageRequested()
    signal flushRequested()
    signal viewToggled(string area, bool shown)
    signal moduleRequested(string id)
    signal shotOrderPicked(string order)
    signal zoomRequested(string how)
    signal playRequested()
    signal speakRequested()
    signal scriptRequested(int line)
    signal planRequested()
    signal heightRequested()
    signal versionRequested(string what)
    signal shotRequested(string what)
    /// The palette button or Ctrl+K.
    signal paletteRequested()

    /// The actions of the menus and buttons, in the order of the palette.
    readonly property var entries: [actNew, actOpen, actProject, actBook, actSave, actClose, actBackground, actBackgroundRemove, actScriptImport, actTitlePage, actScriptPdf, actTreatmentPdf, actScriptFdx, actScriptFadeIn, actScriptOsf].concat(freeCommands.actions,
                                    [actHeights, actScript, actShot, actTimeline, actFocus, actUndo, actRedo],
                                    moduleCommands.actions, exportCommands.actions, shotViews.actions, zoom.actions,
                                    pageExports.actions, reportCommands.actions, viewCommands.actions, objectCommands.actions,
                                    playCommands.actions, navCommands.actions, armCommands.actions, jumpCommands.actions,
                                    versionCommands.actions, scriptView.actions, shotCommands.actions, help.actions)

    property alias actNew: actNew
    property alias actOpen: actOpen
    property alias actProject: actProject
    property alias actSave: actSave
    property alias actClose: actClose
    property alias actBackground: actBackground
    property alias actBackgroundRemove: actBackgroundRemove
    property alias actScriptImport: actScriptImport
    property alias actTitlePage: actTitlePage
    property alias actScriptPdf: actScriptPdf
    property alias actTreatmentPdf: actTreatmentPdf
    property alias actScriptFdx: actScriptFdx
    property alias actScriptFadeIn: actScriptFadeIn
    property alias actScriptOsf: actScriptOsf
    property alias actHeights: actHeights
    property alias actScript: actScript
    property alias actShot: actShot
    property alias actTimeline: actTimeline
    property alias actFocus: actFocus
    property alias actUndo: actUndo
    property alias actRedo: actRedo
    property alias actPalette: actPalette
    property alias exportCommands: exportCommands
    property alias pageExports: pageExports
    property alias reportCommands: reportCommands
    property alias freeCommands: freeCommands
    property alias viewCommands: viewCommands
    property alias shotViews: shotViews
    property alias zoom: zoom
    property alias jumpCommands: jumpCommands
    property alias scriptView: scriptView
    property alias help: help
    property alias objectCommands: objectCommands

    CommandAction {
        id: actNew
        cmd: "project.new"
        group: "file"
        text: root.texts.t("menu.new")
        shortcut: "Ctrl+N"
        keyName: root.keyName
        enabled: !root.locked
        onTriggered: root.newRequested()
    }
    CommandAction {
        id: actOpen
        cmd: "project.open"
        group: "file"
        text: root.texts.t("menu.open")
        shortcut: "Ctrl+O"
        keyName: root.keyName
        enabled: !root.locked
        onTriggered: root.openRequested()
    }
    CommandAction {
        id: actProject
        cmd: "project.edit"
        group: "file"
        text: root.texts.t("menu.project")
        enabled: root.controller.loaded && !root.locked
        onTriggered: root.projectRequested()
    }
    CommandAction {
        id: actBook
        cmd: "book.match"
        group: "file"
        text: root.texts.t("book.command")
        enabled: root.controller.loaded && !root.locked && (root.project.questions || []).length > 0
        onTriggered: root.bookRequested()
    }
    CommandAction {
        id: actSave
        cmd: "project.save"
        group: "file"
        text: root.texts.t("menu.save")
        shortcut: "Ctrl+S"
        keyName: root.keyName
        enabled: root.controller.loaded
        onTriggered: {
            root.flushRequested()
            root.controller.save()
        }
    }
    CommandAction {
        id: actClose
        cmd: "project.close"
        group: "file"
        text: root.texts.t("menu.close")
        shortcut: "Ctrl+W"
        keyName: root.keyName
        enabled: root.controller.loaded && !root.locked
        onTriggered: root.closeRequested()
    }
    CommandAction {
        id: actBackground
        cmd: "background.set"
        group: "file"
        text: root.texts.t("menu.background")
        enabled: !root.locked && root.controller.loaded
        onTriggered: root.backgroundRequested()
    }
    CommandAction {
        id: actBackgroundRemove
        cmd: "background.remove"
        group: "file"
        text: root.texts.t("menu.backgroundRemove")
        enabled: !root.locked && root.controller.loaded && root.controller.hasBackground
        onTriggered: root.controller.removeBackground()
    }

    CommandAction {
        id: actScriptImport
        cmd: "script.import"
        group: "file"
        text: root.texts.t("script.import")
        enabled: root.controller.loaded && !root.locked
        onTriggered: root.scriptImportRequested()
    }

    CommandAction {
        id: actTitlePage
        cmd: "script.titlePage"
        group: "file"
        text: root.texts.t("titlepage.title")
        enabled: root.controller.loaded && !root.locked
        onTriggered: root.titlePageRequested()
    }

    // DB-70: the screenplay as PDF; asks how, then where.
    CommandAction {
        id: actScriptPdf
        cmd: "export.scriptpdf"
        group: "export"
        text: root.texts.t("script.pdf")
        enabled: root.controller.loaded
        onTriggered: scriptPdfDialog.request()
    }
    ScriptPdfDialog {
        id: scriptPdfDialog
        objectName: "scriptPdfDialog"
        texts: root.texts
        controller: root.controller
        papers: (root.project.papers || []).filter(p => (root.project.script_papers || []).includes(p.id))
        projectPaper: root.project.script ? root.project.script.paper : ""
        versions: root.project.script_versions || 0
    }

    // K-18: the treatment as PDF; asks the paper, then where.
    CommandAction {
        id: actTreatmentPdf
        cmd: "export.treatmentpdf"
        group: "export"
        text: root.texts.t("script.treatment")
        enabled: root.controller.loaded
        onTriggered: treatmentPdfDialog.request()
    }
    ScriptPdfDialog {
        id: treatmentPdfDialog
        objectName: "treatmentPdfDialog"
        treatment: true
        texts: root.texts
        controller: root.controller
        papers: (root.project.papers || []).filter(p => (root.project.script_papers || []).includes(p.id))
        projectPaper: root.project.script ? root.project.script.paper : ""
    }

    // DB-72: the screenplay as a Final Draft file; asks only where.
    CommandAction {
        id: actScriptFdx
        cmd: "export.scriptfdx"
        group: "export"
        text: root.texts.t("script.fdx")
        enabled: root.controller.loaded
        onTriggered: scriptFdxDialog.request()
    }
    ScriptFileDialog {
        id: scriptFdxDialog
        objectName: "scriptFdxDialog"
        texts: root.texts
        controller: root.controller
        suffix: "fdx"
        pickKey: "script.fdxPick"
        filterKey: "script.fdxFilter"
        exportCall: "exportScriptFdx"
        parentWindow: root.Window.window
    }

    // K-07: the screenplay as a Fade In file; asks only where.
    CommandAction {
        id: actScriptFadeIn
        cmd: "export.scriptfadein"
        group: "export"
        text: root.texts.t("script.fadeIn")
        enabled: root.controller.loaded
        onTriggered: scriptFadeInDialog.request()
    }
    ScriptFileDialog {
        id: scriptFadeInDialog
        objectName: "scriptFadeInDialog"
        texts: root.texts
        controller: root.controller
        suffix: "fadein"
        pickKey: "script.fadeInPick"
        filterKey: "script.fadeInFilter"
        exportCall: "exportScriptFadein"
        parentWindow: root.Window.window
    }

    // K-09: the screenplay as an Open Screenplay file (the Fade In XML unpacked).
    CommandAction {
        id: actScriptOsf
        cmd: "export.scriptosf"
        group: "export"
        text: root.texts.t("script.osf")
        enabled: root.controller.loaded
        onTriggered: scriptOsfDialog.request()
    }
    ScriptFileDialog {
        id: scriptOsfDialog
        objectName: "scriptOsfDialog"
        texts: root.texts
        controller: root.controller
        suffix: "osf"
        pickKey: "script.osfPick"
        filterKey: "script.osfFilter"
        exportCall: "exportScriptOsf"
        parentWindow: root.Window.window
    }

    ExportDialog {
        id: exportDialog
        objectName: "exportDialog"
        texts: root.texts
        controller: root.controller
        order: root.shotOrder
        shot: root.shot
        papers: root.project.papers || []
        orientations: root.project.orientations || []
        formats: root.project.formats || []
        video: root.project.video || ({})
        reportFormats: root.project.report_formats || []
        projectSize: root.project.paper_size || ""
        projectOrientation: root.project.paper_orientation || ""
    }
    ExportCommands {
        id: exportCommands
        texts: root.texts
        controller: root.controller
        dialog: exportDialog
        keyName: root.keyName
    }

    // LH-87: one page per shot or per camera, its camera strong and the rest faded.
    PageExports {
        id: pageExports
        texts: root.texts
        controller: root.controller
        dialog: exportDialog
    }

    // DB-61: the reports, as the file dialog takes them.
    ReportCommands {
        id: reportCommands
        texts: root.texts
        controller: root.controller
        dialog: exportDialog
        versions: root.project.script_versions || 0
    }

    FreeCommands {
        id: freeCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
    }
    // Height missing (Shift+H, LH-93): selects the next object without one; its card takes the
    // typed height.
    CommandAction {
        id: actHeights
        cmd: "view.heights"
        group: "view"
        text: root.texts.t("height.next")
        shortcut: "Shift+H"
        keyName: root.keyName
        enabled: root.controller.loaded && !root.locked && root.controller.missingHeights > 0
        onTriggered: {
            if (root.controller.nextMissingHeight()) {
                root.heightRequested()
            }
        }
    }
    // The commands of an object and of a bound label (LH-114 to LH-116, LH-118).
    ObjectCommands { id: objectCommands; texts: root.texts; controller: root.controller; locked: root.locked; keyName: root.keyName }

    // Saved views (LH-119) and the sketch pen's clear command (LH-120).
    ViewCommands {
        id: viewCommands
        objectName: "viewCommands"
        texts: root.texts
        controller: root.controller
        locked: root.locked
    }
    // The areas toggle; the window keeps what is shown and hands it back.
    CommandAction {
        id: actScript
        cmd: "view.script"
        group: "view"
        text: root.texts.t("toggle.script")
        checkable: true
        checked: root.showScript
        enabled: root.controller.loaded
        onToggled: root.viewToggled("script", checked)
    }
    CommandAction {
        id: actShot
        cmd: "view.shot"
        group: "view"
        text: root.texts.t("toggle.shot")
        checkable: true
        checked: root.showShot
        enabled: root.controller.loaded
        onToggled: root.viewToggled("shot", checked)
    }
    CommandAction {
        id: actTimeline
        cmd: "view.timeline"
        group: "view"
        text: root.texts.t("toggle.timeline")
        checkable: true
        checked: root.showTimeline
        enabled: root.controller.loaded
        onToggled: root.viewToggled("timeline", checked)
    }
    // D-71: the plan alone; the columns and the timeline come back with the same key.
    CommandAction {
        id: actFocus
        cmd: "view.focus"
        group: "view"
        text: root.texts.t("toggle.focus")
        shortcut: "Ctrl+Shift+F"
        keyName: root.keyName
        checkable: true
        checked: root.focused
        enabled: root.controller.loaded && root.module === "stellprobe"
        onToggled: root.viewToggled("focus", checked)
    }

    // D-12: Ctrl+1 to Ctrl+N and "Go to" in the palette; the window switches the module.
    ModuleCommands {
        id: moduleCommands
        texts: root.texts
        controller: root.controller
        modules: root.modules
        locked: root.locked
        keyName: root.keyName
        onRequested: id => root.moduleRequested(id)
    }

    ShotViewCommands {
        id: shotViews
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
        cameraViews: root.showCameraViews
        description: root.showShotDescription
        shotOrder: root.shotOrder
        onToggled: (area, shown) => root.viewToggled(area, shown)
        onOrderPicked: order => root.shotOrderPicked(order)
    }

    // New, copy, delete, version, renumber and the storyboard picture of a shot (LH-70, LH-74,
    // LH-76); the window opens the shot area's dialogs.
    ShotCommands {
        id: shotCommands
        texts: root.texts
        controller: root.controller
        row: root.shot
        locked: root.locked
        keyName: root.keyName
        onRequested: what => root.shotRequested(what)
    }

    // Zoom of the plan; the window hands it on.
    ZoomCommands {
        id: zoom
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
        onRequested: how => root.zoomRequested(how)
    }

    NavCommands {
        id: navCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
    }

    VersionCommands {
        id: versionCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
        module: root.module
        onRequested: what => root.versionRequested(what)
    }

    ScriptViewCommands {
        id: scriptView
        texts: root.texts
        controller: root.controller
        locked: root.locked
        module: root.module
        flow: root.scriptFlow
        keyName: root.keyName
        source: root.showScriptSource
        onToggled: (area, shown) => root.viewToggled(area, shown)
    }

    JumpCommands {
        id: jumpCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
        onScriptRequested: line => root.scriptRequested(line)
        onPlanRequested: root.planRequested()
    }

    PlayCommands {
        id: playCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
        speechAvailable: root.speechAvailable
        onRequested: root.playRequested()
        onSpeakRequested: root.speakRequested()
    }

    ArmCommands {
        id: armCommands
        texts: root.texts
        controller: root.controller
        locked: root.locked
        keyName: root.keyName
    }

    // F1: the keys of the palette, and the palette's own, in one list (NF-06).
    HelpCommands {
        id: help
        texts: root.texts
        keyName: root.keyName
        commands: root.helpCommands
    }

    CommandAction {
        id: actUndo
        cmd: "edit.undo"
        group: "edit"
        text: root.texts.t("menu.undo")
        icon.name: "edit-undo"
        shortcut: "Ctrl+Z"
        keyName: root.keyName
        enabled: root.controller.loaded && root.controller.canUndo
        onTriggered: root.controller.undo()
    }
    CommandAction {
        id: actRedo
        cmd: "edit.redo"
        group: "edit"
        text: root.texts.t("menu.redo")
        icon.name: "edit-redo"
        shortcut: "Ctrl+Shift+Z"
        keyName: root.keyName
        enabled: root.controller.loaded && root.controller.canRedo
        onTriggered: root.controller.redo()
    }
    CommandAction {
        id: actPalette
        group: "edit"
        text: root.texts.t("menu.commands")
        icon.name: "edit-find"
        shortcut: "Ctrl+K"
        keyName: root.keyName
        enabled: root.controller.loaded
        onTriggered: root.paletteRequested()
    }
}
