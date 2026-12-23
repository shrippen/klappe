import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import QtQuick.Dialogs
import QtCore
import io.github.shrippen.klappe
import "ShotData.js" as ShotData

// E-14 and D-02, D-03 (planung/DESIGN.md): header on top, tool bar below, script left, plan in
// the middle, shot right, timeline below. Script, shot and timeline fold away (View menu). The
// work area (Workspace.qml) changes with the window's width (D-09).
//
//  ┌ KLAPPE  Projekt › Szene 12 › Plan A ▾    Datei  Ausgeben  Ansicht  ↶ ↷ ⌕ ┐
//  ├ Auswahl Wand Objekt Figur Kamera Licht …                 Einrasten        ┤
//  │ Drehbuch │            Plan             │ Shot 12.3                        │
//  ├──────────┴─────────────────────────────┴──────────────────────────────────┤
//  │ Zeitleiste: Schnittfolge, Figuren, Kameras, Licht                         │
//  └───────────────────────────────────────────────────────────────────────────┘
Kirigami.ApplicationWindow {
    id: root

    title: texts.t("app.name") + (ctl.loaded ? " – " + ctl.title : "")
    width: Kirigami.Units.gridUnit * 80
    height: Kirigami.Units.gridUnit * 50
    minimumWidth: Kirigami.Units.gridUnit * 40
    minimumHeight: Kirigami.Units.gridUnit * 26
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None
    color: KanteStyle.backgroundColor

    property bool showTimeline: true
    property bool showCameraViews: true
    property bool showShotDescription: false
    // D-11: the modules of the bar, in its order (D-12: Ctrl+1 first). A new module is one entry
    // here, its view below with `visible: root.module === <id>`, and its texts `module.<id>`.
    readonly property var modules: [
        { id: "screenplay", name: "module.screenplay", icon: "document-edit" },
        { id: "stellprobe", name: "module.stellprobe", icon: "view-split-left-right" },
        { id: "breakdown", name: "module.breakdown", icon: "view-list-details" },
        { id: "schedule", name: "module.schedule", icon: "view-calendar-list" },
        { id: "casting", name: "module.casting", icon: "view-media-artist" },
        { id: "team", name: "module.team", icon: "system-users" },
        { id: "locations", name: "module.locations", icon: "mark-location" },
        { id: "material", name: "module.material", icon: "folder-video" },
        { id: "reports", name: "module.reports", icon: "x-office-spreadsheet" }
    ]
    // The open module; the settings keep it over a restart (an unknown stored id gives Stellprobe).
    readonly property string module: modules.some(m => m.id === windowStore.module) ? windowStore.module : "stellprobe"
    readonly property bool inStellprobe: module === "stellprobe"

    // Sends what is typed and not in the session yet: the form field with the cursor, which sends
    // when it is left, and the screenplay. Saving and closing do not leave a field by themselves.
    function flush() {
        if (root.activeFocusItem) {
            leaveAndReturn(root.activeFocusItem)
        }
        screenplay.flush()
    }

    // The field keeps what is selected; one that closes when it is left (the measure of the plan)
    // does not get the keyboard back.
    function leaveAndReturn(field) {
        const [start, end] = [field.selectionStart, field.selectionEnd]
        field.focus = false
        if (!field.visible) {
            return
        }

        field.forceActiveFocus()
        if (end > start) {
            field.select(start, end)
        }
    }

    // Typing in the screenplay goes to the session at once, then the module changes.
    function openModule(id) {
        screenplay.flush()
        windowStore.module = id
    }

    // A scene of a report (a double click on its row): the screenplay, the cursor at its heading.
    function showScene(id) {
        ctl.selectScene(id)
        openModule("screenplay")
        screenplay.showScene(id)
    }

    Controller { id: ctl }
    SpeechVoice { id: speechVoice }
    // Reading the dialogue aloud stays over a restart (LH-64).
    Settings {
        id: playback
        category: "playback"
        property bool speak: false
    }
    Texts { id: texts; source: ctl.texts }
    // The window's state that stays over a restart, like the layout of the workspace.
    Settings {
        id: windowStore
        category: "window"
        property string module: "stellprobe"
    }

    Binding { target: KanteStyle; property: "kind"; value: KanteStyle.Kind.Kante }
    KanteScope { target: root.contentItem }

    // How often the window looks for a card offload of this machine (D-70).
    readonly property int abzugLookMs: 3000
    readonly property var shots: ShotData.of(ctl.shotsJson)
    readonly property var selected: shots.find(s => s.id === ctl.selectedShot) || null

    pageStack.initialPage: Kirigami.Page {
        id: page
        padding: 0
        background: Rectangle { color: KanteStyle.backgroundColor }

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            AppHeader {
                objectName: "header"
                Layout.fillWidth: true
                Layout.margins: Kirigami.Units.smallSpacing
                texts: texts
                controller: ctl
                shot: root.selected
                tools: planTools
                locked: backupNotice.blocking
                showScript: workspace.scriptShown
                showShot: workspace.shotShown
                showTimeline: workspace.timelineOn
                focused: workspace.focused
                modules: root.modules
                module: root.module
                showCameraViews: root.showCameraViews
                showShotDescription: root.showShotDescription
                showScriptSource: screenplay.sourceShown
                scriptFlow: screenplay.layout === "flow"
                shotOrder: workspace.shotOrder
                onNewRequested: root.switchProject(() => newFolderDialog.open())
                onOpenRequested: root.switchProject(() => openFolderDialog.open())
                onCloseRequested: guard.run(() => ctl.closeProject(), "project.closeSave")
                onProjectRequested: projectDialog.open()
                onSyncConflictsRequested: syncConflicts.open()
                onSyncHeldRequested: syncHeld.open()
                onBookRequested: bookDialog.open()
                onTemplateImportRequested: templateImportDialog.open()
                onTemplateExportRequested: templateExportDialog.open()
                onBackgroundRequested: backgroundDialog.open()
                onScriptImportRequested: scriptImport.start()
                onTitlePageRequested: {
                    root.openModule("screenplay")
                    screenplay.showTitlePage()
                }
                onVersionRequested: what => what === "lock" ? screenplay.askLock() : screenplay.askCompare("")
                onFlushRequested: root.flush()
                onViewToggled: (area, shown) => {
                    switch (area) {
                    case "script":
                    case "shot":
                    case "timeline": workspace.setArea(area, shown); break
                    case "focus": workspace.focused = shown; break
                    case "cameraViews": root.showCameraViews = shown; break
                    case "shotDescription": root.showShotDescription = shown; break
                    case "scriptSource": screenplay.showSource(shown); break
                    case "scriptLint": screenplay.lint.open(); break
                    case "scriptGoto": screenplay.gotoBar.open(); break
                    }
                }
                onShotOrderPicked: order => workspace.shotOrder = order
                onZoomRequested: how => workspace.zoomPlan(how)
                onPlayRequested: workspace.togglePlay()
                speechAvailable: speechVoice.available
                onSpeakRequested: playback.speak = !playback.speak
                onModuleRequested: id => root.openModule(id)
                onScriptRequested: line => {
                    root.openModule("stellprobe")
                    workspace.revealScript(line)
                }
                onPlanRequested: {
                    root.openModule("stellprobe")
                    workspace.revealPlan()
                }
                onHeightRequested: workspace.focusHeight()
                onShotRequested: what => {
                    root.openModule("stellprobe")
                    workspace.askShot(what)
                }
            }

            StartPage {
                Layout.fillWidth: true
                Layout.fillHeight: true
                visible: !ctl.loaded
                texts: texts
                controller: ctl
                onNewRequested: root.switchProject(() => newFolderDialog.open())
                onOpenRequested: root.switchProject(() => openFolderDialog.open())
                onRecentRequested: path => ctl.openProject(path)
                onBlankRequested: ctl.openBlank()
                onExampleRequested: ctl.openExample()
                onForgetRequested: path => ctl.forgetRecent(path)
            }

            // D-11: the module bar at the left edge, the module's own area beside it.
            RowLayout {
                visible: ctl.loaded
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 0

                ModuleBar {
                    Layout.fillHeight: true
                    // Like the keys: no switch while the backup question waits.
                    enabled: !backupNotice.blocking
                    texts: texts
                    modules: root.modules
                    module: root.module
                    keyName: sequence => sequence.replace("Ctrl", texts.t("key.ctrl"))
                    onPicked: id => root.openModule(id)
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 0

                    // Tool bar: the drawing tools.
                    RowLayout {
                        visible: ctl.loaded && root.inStellprobe
                        Layout.fillWidth: true
                        // Its overflow is for the narrow-window step (D-09); it must not widen the header.
                        Layout.minimumWidth: 0
                        Layout.leftMargin: Kirigami.Units.smallSpacing
                        Layout.rightMargin: Kirigami.Units.smallSpacing
                        spacing: Kirigami.Units.smallSpacing

                        // Locked while the backup question is open (its buttons dim themselves); the
                        // view toggles stay usable.
                        PlanTools {
                            id: planTools
                            enabled: !backupNotice.blocking
                            Layout.fillWidth: true
                            Layout.minimumWidth: 0
                            // The options need the full 1400 px of D-09; a module bar beside the work area takes some.
                            compact: workspace.width < workspace.wideMin
                            words: workspace.tier === Workspace.Tier.Wide
                            texts: texts
                            controller: ctl
                            // D-48: the plan draws by mode (cones, lengths).
                            onModeChanged: ctl.setMode(mode)
                            onImportRequested: libraryImportDialog.open()
                            onExportRequested: libraryExportDialog.open()
                        }
                    }

                    Kirigami.Separator { Layout.fillWidth: true; visible: ctl.loaded && root.inStellprobe }

                    AsideNotice {
                        Layout.fillWidth: true
                        Layout.margins: Kirigami.Units.smallSpacing
                        controller: ctl
                    }

                    DeviceNotice {
                        Layout.fillWidth: true
                        Layout.margins: Kirigami.Units.smallSpacing
                        controller: ctl
                    }

                    BookNotice {
                        Layout.fillWidth: true
                        Layout.margins: Kirigami.Units.smallSpacing
                        texts: texts
                        controller: ctl
                        onMatchRequested: bookDialog.open()
                    }

                    OutsideNotice {
                        Layout.fillWidth: true
                        Layout.margins: Kirigami.Units.smallSpacing
                        texts: texts
                        controller: ctl
                    }

                    BackupNotice {
                        id: backupNotice
                        Layout.fillWidth: true
                        Layout.margins: Kirigami.Units.smallSpacing
                        texts: texts
                        controller: ctl
                    }

                    Workspace {
                        id: workspace
                        objectName: "workspace"
                        tierWidth: root.width
                        visible: ctl.loaded && root.inStellprobe
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                        tool: planTools.tool
                        mode: planTools.mode
                        toolHint: planTools.hint
                        onSelectToolRequested: planTools.tool = "select"
                        shot: root.selected
                        showTimeline: root.showTimeline
                        cameraViews: root.showCameraViews
                        shotDescription: root.showShotDescription
                        locked: backupNotice.blocking
                        voice: speechVoice
                        speak: playback.speak
                        onSpeakToggled: on => playback.speak = on
                        onTimelineToggled: shown => root.showTimeline = shown
                        onProjectEntryRequested: (kind, id) => projectDialog.openAt(kind, id)
                        onNewLocationRequested: (name, place) => projectDialog.openNewLocation(name, place)
                        onScriptImportRequested: scriptImport.start()
                        onScreenplayRequested: root.openModule("screenplay")
                    }

                    BreakdownView {
                        objectName: "breakdown"
                        visible: ctl.loaded && root.module === "breakdown"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                    }

                    DrehplanView {
                        objectName: "schedule"
                        visible: ctl.loaded && root.module === "schedule"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        tierWidth: root.width
                        texts: texts
                        controller: ctl
                    }

                    CastingView {
                        objectName: "casting"
                        visible: ctl.loaded && root.module === "casting"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                    }

                    TeamView {
                        objectName: "team"
                        visible: ctl.loaded && root.module === "team"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                    }

                    LocationsView {
                        objectName: "locations"
                        visible: ctl.loaded && root.module === "locations"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                        onSceneRequested: (id, inBook) => {
                            if (inBook) {
                                root.showScene(id)
                                return
                            }
                            ctl.selectScene(id)
                            root.openModule("stellprobe")
                        }
                        onPlaceRequested: id => projectDialog.openAt("place", id)
                    }

                    MaterialView {
                        objectName: "material"
                        visible: ctl.loaded && root.module === "material"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                    }

                    ReportsView {
                        objectName: "reports"
                        visible: ctl.loaded && root.module === "reports"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                        onScreenplayRequested: root.openModule("screenplay")
                        onScheduleRequested: root.openModule("schedule")
                        onSceneRequested: id => root.showScene(id)
                    }

                    ScreenplayView {
                        id: screenplay
                        objectName: "screenplay"
                        visible: ctl.loaded && root.module === "screenplay"
                        enabled: !backupNotice.blocking
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        texts: texts
                        controller: ctl
                        onImportRequested: scriptImport.start()
                    }
                }
            }
        }
    }

    AppFileDialog {
        id: backgroundDialog
        returnTo: root
        title: texts.t("background.pick")
        nameFilters: [texts.t("background.filter")]
        onAccepted: ctl.setBackground(selectedFile.toString())
    }

    AppFileDialog {
        id: libraryImportDialog
        returnTo: root
        title: texts.t("library.importPick")
        nameFilters: [texts.t("library.filter")]
        onAccepted: ctl.importLibrary(selectedFile.toString(), "objects")
    }
    AppFileDialog {
        id: libraryExportDialog
        returnTo: root
        title: texts.t("library.exportPick")
        nameFilters: [texts.t("library.filter")]
        fileMode: FileDialog.SaveFile
        defaultSuffix: "toml"
        onAccepted: ctl.exportLibrary(selectedFile.toString(), "objects")
    }

    AppFileDialog {
        id: templateImportDialog
        returnTo: root
        title: texts.t("template.importPick")
        nameFilters: [texts.t("template.filter")]
        onAccepted: ctl.importLibrary(selectedFile.toString(), "templates")
    }
    AppFileDialog {
        id: templateExportDialog
        returnTo: root
        title: texts.t("template.exportPick")
        nameFilters: [texts.t("template.filter")]
        fileMode: FileDialog.SaveFile
        defaultSuffix: "toml"
        onAccepted: ctl.exportLibrary(selectedFile.toString(), "templates")
    }

    ScriptImport {
        id: scriptImport
        texts: texts
        controller: ctl
        onQuestionsRequested: bookDialog.open()
    }

    // A file may have changed outside while the window was in the background (the terminal
    // beside it, a Git pull): typing is sent first, then the folder is compared.
    onActiveChanged: {
        if (!active || !ctl.loaded) {
            return
        }
        screenplay.flush()
        ctl.checkOutside()
    }

    OutsideToast { controller: ctl }
    OutsideDialog {
        id: outsideDialog
        texts: texts
        controller: ctl
    }
    Connections {
        target: ctl
        function onOutsideAsked() {
            outsideDialog.open()
        }
    }
    // D-65: an assistant reads and changes the screenplay as typed so far; its change is made
    // in the editor, shown first, so Ctrl+Z there takes it back.
    Connections {
        target: ctl
        function onAssistantCalls() {
            screenplay.flush()
        }
        function onAssistantEditsScript(from, to, text) {
            root.openModule("screenplay")
            screenplay.assistantEdit(from, to, text)
        }
    }

    ProjectGuard {
        id: guard
        texts: texts
        controller: ctl
        flush: () => root.flush()
    }

    function switchProject(action) {
        guard.run(action, "project.switchSave")
    }

    AppFolderDialog {
        id: newFolderDialog
        returnTo: root
        title: texts.t("project.pickNew")
        onAccepted: newProjectDialog.show(selectedFolder.toString())
    }
    AppFolderDialog {
        id: openFolderDialog
        returnTo: root
        title: texts.t("project.pickOpen")
        onAccepted: ctl.openProject(selectedFolder.toString())
    }
    NewProjectDialog {
        id: newProjectDialog
        texts: texts
        controller: ctl
    }
    ProjectDialog {
        id: projectDialog
        texts: texts
        controller: ctl
    }
    SyncConflictDialog {
        id: syncConflicts
        texts: texts
        controller: ctl
    }
    SyncHeldDialog {
        id: syncHeld
        texts: texts
        controller: ctl
    }
    BookDialog {
        id: bookDialog
        texts: texts
        controller: ctl
    }

    // The projects opened last: the app's settings keep them, the controller orders them.
    Settings {
        id: recent
        category: "recent"
        property string projects: "[]"
    }
    Connections {
        target: ctl
        function onRecentStoreChanged() {
            recent.projects = ctl.recentStore
        }
    }
    Component.onCompleted: {
        ctl.loadRecent(recent.projects)
        ctl.serveAssistant()
        // The project opened at start syncs too; a later one does it on opening.
        ctl.syncOpen()
    }

    // Closing keeps the last seconds too: they go to the backup, offered at the next open.
    onClosing: {
        root.flush()
        ctl.autosave()
    }

    // Backs up unsaved changes while a project is open; errors reach the status line.
    Timer {
        interval: ctl.autosaveMs
        running: ctl.loaded
        repeat: true
        onTriggered: ctl.autosave()
    }

    // A card offload of this machine (D-70) is read in at once, also while the project is open:
    // a look at the report's time costs next to nothing, a read runs on a thread of its own.
    Timer {
        interval: abzugLookMs
        running: ctl.loaded
        repeat: true
        onTriggered: ctl.checkAbzug()
    }

    // Tests and release screenshots: --screenshot PATH [--screenshot-after MS], then quit.
    Timer {
        interval: Math.max(100, ctl.screenshotAfter)
        running: ctl.screenshotPath !== ""
        onTriggered: {
            // The window itself has no engine to grab with; the page has (Kontra's lesson).
            page.grabToImage(function(result) {
                result.saveToFile(ctl.screenshotPath)
                Qt.quit()
            })
        }
    }
}
