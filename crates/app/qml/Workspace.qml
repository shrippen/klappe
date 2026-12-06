import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtCore
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// D-44 (planung/DESIGN.md): the work area under the tool bar. The plan fills it edge to edge; the
// script column (D-14) and the shot column float over it and fold to a grip at their edge
// (D-50); the timeline stays docked below.
//
//  ┌─┬──────────────────────────────────┬─┐
//  │ │ ┌────────┐   Plan, edge to edge  │ │ Ebenen
//  │S│ │ Szenen │                       │S│ ┌──────┐┌────────┐
//  │c│ │ Text   │                       │h│ │Felder││ Shots  │
//  │.│ │        │ Maßstab    [- 87 % +] │ │ │      ││        │
//  │ │ └────────┘                       │ │ └──────┘└────────┘
//  ├─┴────────────────≡─────────────────┴─┤
//  │              Zeitleiste              │
//  └──────────────────────────────────────┘
// The fields of the selected shot (D-71) are a column left of the shot column, there only while
// a shot is selected. The divider over the timeline sets its height (a double click folds it to
// its bar, the settings keep both); its tracks scroll inside. The focus key (`focused`) hides
// the columns and the timeline: the plan takes the whole window.
// Wide (>= 1400): the columns start as the settings left them. Medium (1000-1400) and Narrow
// (< 1000, D-09): they start folded as grips, so the plan has the room; a grip or the View menu
// opens one. The step is kept for that and for the widths: drag the handle on a column's inner
// edge (a double click folds it); the widths are kept in the settings.
Item {
    id: work

    enum Tier {
        Wide,
        Medium,
        Narrow
    }

    required property var texts
    required property var controller
    /// Dialogue is read aloud while playing (LH-64) by `voice` (SpeechVoice), the window's choice.
    property var voice: null
    property bool speak: false
    signal speakToggled(bool on)
    /// The View menu shows or hides the timeline (`showTimeline`, the window's).
    signal timelineToggled(bool shown)

    // The scene on view as the script's head shows it: { id, number, heading, inBook } or null.
    readonly property var sceneOnView: {
        if (!controller.projectJson || !controller.sceneId) {
            return null
        }
        return ProjectData.of(controller.projectJson).scenes.find(s => s.id === controller.sceneId) || null
    }

    // The script's cards ask to change a scene (`kind` "scene") or a character in the project dialog.
    signal projectEntryRequested(string kind, string id)
    /// A scene without a location asks for a new one, named `name`, for the scripted location `place` or, when that is empty, for itself (D-21).
    signal newLocationRequested(string name, string place)
    /// The script's empty column asks to load a screenplay or to open the screenplay view (D-17).
    signal scriptImportRequested()
    signal screenplayRequested()
    /// The tool bar's tool.
    property string tool: "select"
    /// The working mode (D-01): "build" shows the wall lengths always (D-48).
    property string mode: "build"
    /// What the tool's next click does (PlanTools `hint`).
    property string toolHint: ""
    /// The plan asks for the select tool (Escape).
    signal selectToolRequested()
    /// The shot on view in the shot panel.
    property var shot: null
    property bool showTimeline: true
    /// The focus key (D-71): the columns and the timeline are hidden, the plan has the window.
    property bool focused: false
    /// The camera pictures in the plan (LH-113) and the long description in the shot table (LH-112).
    property bool cameraViews: true
    property bool shotDescription: false
    /// The backup question is open: the work area dims and is locked.
    property bool locked: false

    readonly property int wideMin: 1400
    readonly property int mediumMin: 1000
    /// The width the step is judged by: the window's (D-09), which is more than this item's
    /// when a module bar stands beside it.
    property real tierWidth: width
    readonly property int tier: tierWidth >= wideMin ? Workspace.Tier.Wide
                              : tierWidth >= mediumMin ? Workspace.Tier.Medium : Workspace.Tier.Narrow
    readonly property real paneMin: Kirigami.Units.gridUnit * 12
    readonly property real paneMax: Kirigami.Units.gridUnit * 40
    readonly property real paneDefault: Kirigami.Units.gridUnit * 20
    /// The free area between the open columns stays at least this wide: a column that would take it
    /// folds the other one (D-44, "one column when narrow").
    readonly property real planMin: Kirigami.Units.gridUnit * 22
    readonly property var _leftTabs: ["scenes", "text"]

    /// What the View menu shows as on: the column is open.
    /// (While focused (D-71) no column shows.)
    readonly property bool scriptShown: !focused && !scriptFolded
    readonly property bool shotShown: !focused && !shotFolded
    /// Widths in px, as the handles set them; a folded column shows only its grip. Wide keeps its
    /// folds, the other steps start folded and keep theirs apart (`_foldKey`).
    property alias scriptWidth: store.scriptWidth
    property alias shotWidth: store.shotWidth
    /// Both open would leave the plan between them less than `planMin`: one column then (the shot
    /// column yields when both were left open and the window shrank; the settings keep the choice).
    readonly property bool _bothFit: width - 2 * gripWidth - 2 * paneMin >= planMin
    readonly property bool scriptFolded: store[_foldKey("script")]
    readonly property bool shotFolded: store[_foldKey("shot")] || (!scriptFolded && !_bothFit)
    /// The left column's tab, remembered (D-14): "scenes" or "text".
    property alias leftTab: store.leftTab
    /// The shot list's view and order, remembered (D-05).
    property alias shotView: store.shotView
    property alias shotOrder: store.shotOrder
    /// The timeline shows all tracks, not only the cut order and the selection's (D-45), remembered.
    property alias allTracks: store.allTracks
    /// The timeline's height and whether it is folded to its bar (D-71), remembered.
    property alias timelineHeight: store.timelineHeight
    property alias timelineFolded: store.timelineFolded
    /// The plan's grid is drawn (D-48), remembered.
    property alias gridShown: store.gridShown
    /// The wall lengths outside the build mode (D-48), remembered; the controller draws them.
    property alias lengthsShown: store.lengthsShown

    /// The selected object's card takes the height (LH-93).
    function focusHeight() {
        plan.focusHeight()
    }

    /// Zooms the plan: "in", "out" or "fit".
    function zoomPlan(how) {
        plan.zoomBy(how)
    }

    function togglePlay() {
        timeline.togglePlay()
    }

    function _foldKey(name) {
        return name + (tier === Workspace.Tier.Wide ? "Folded" : "FoldedCompact")
    }

    /// Folds the column `name` ("script" or "shot") to its grip, or opens it, for this step. The
    /// one place every way of opening goes through (grip, handle, View menu, jump into the
    /// script): where both would not fit, opening one folds the other.
    function fold(name, folded) {
        const other = name === "script" ? "shot" : "script"
        // What shows now, also a column that is only folded for lack of room: folding one never
        // opens the other, so that one is stored as it shows.
        const otherFolded = other === "script" ? scriptFolded : shotFolded

        // Opening what already shows open changes nothing.
        if (!folded && !(name === "script" ? scriptFolded : shotFolded)) {
            return
        }

        store[_foldKey(name)] = folded
        if (folded) {
            store[_foldKey(other)] = otherFolded
        } else if (!_bothFit) {
            store[_foldKey(other)] = true
        }
    }

    /// The View menu's toggle for `name` ("script" or "shot"): the column opens or folds.
    function setArea(name, shown) {
        // Focus (D-71) shows no area: a request to show one ends it, a fold has nothing to do.
        const wasFocused = focused
        focused = false
        if (wasFocused && !shown) {
            return
        }
        if (name === "timeline") {
            timelineToggled(shown)
            return
        }
        fold(name, !shown)
    }

    /// DB-63: the script on view with line `line` shown and focused (-1: the scene's head).
    function revealScript(line) {
        setArea("script", true)
        leftTab = "text"
        // The pane may just have been made by the step above.
        Qt.callLater(() => {
            if (!_script) {
                return
            }
            line < 0 ? _script.showHead() : _script.showLine(line)
        })
    }

    /// DB-63: the plan on view with the focus on it.
    function revealPlan() {
        plan.focusCanvas()
    }

    /// The script panel on screen, for `revealScript`.
    property var _script: null

    /// A palette command of the shot area (ShotCommands): the column opens and its dialog
    /// `what` ("new", "delete", "image") asks.
    function askShot(what) {
        setArea("shot", true)
        focused = false
        // The pane may just have been made by the step above.
        Qt.callLater(() => {
            const target = what === "image" ? fields : _shot
            if (target) {
                target.ask(what)
            }
        })
    }

    /// The shot panel on screen, for `askShot`.
    property var _shot: null

    /// The most a column may take: the plan keeps `planMin` beside the columns and grips.
    function _limit(other) {
        return Math.max(paneMin, Math.min(paneMax, width - other - 2 * gripWidth - planMin))
    }

    // The remembered widths may not fit this window: the columns are cut to leave the plan its
    // room (the script first, the shot takes what is left); the remembered values stay.
    readonly property real gripWidth: KanteStyle.heightMedium
    readonly property real _shotMin: shotFolded ? 0 : paneMin
    readonly property real scriptApplied: Math.min(scriptWidth, _limit(_shotMin))
    readonly property real shotApplied: Math.min(shotWidth, _limit(_scriptTaken))
    readonly property real _scriptTaken: scriptFolded ? 0 : scriptApplied
    readonly property real _shotTaken: shotFolded ? 0 : shotApplied

    // The fields of the selected shot (D-71) stand left of the shot column while one is selected.
    // They push the plan's edge only while the plan keeps `planMin`; else they float over the plan.
    // No selection folds a column.
    readonly property bool fieldsShown: !focused && !shotFolded && shot !== null
    readonly property real fieldsWidth: Kirigami.Units.gridUnit * 16
    readonly property real _fieldsWidthTaken: fieldsWidth + shotHandle.width
    readonly property real _planFree: width - scriptGrip.width - (scriptFolded ? 0 : scriptApplied)
                                      - shotGrip.width - (shotFolded ? 0 : shotApplied)
    readonly property real _fieldsTaken: fieldsShown && _planFree - _fieldsWidthTaken >= planMin ? _fieldsWidthTaken : 0

    // The timeline's height (D-71): at least its bar with the ruler and one row, at most what leaves
    // the plan `planHeightMin`; folded, its bar alone.
    readonly property real timelineDefault: Kirigami.Units.gridUnit * 11
    readonly property real planHeightMin: Kirigami.Units.gridUnit * 12
    readonly property real timelineMax: Math.max(timeline.rowsMin, height - planHeightMin - timelineHandle.height)
    readonly property real timelineApplied: timelineFolded ? timeline.headHeight
        : Math.max(timeline.rowsMin, Math.min(timelineHeight, timelineMax))
    readonly property bool timelineOn: showTimeline && !focused

    // The left column (D-14): tabs "Szenen" (the project's scene list, D-13) and "Text" (the
    // scene's script). Both stay alive, so the script can be shown from a jump (`revealScript`).
    Component {
        id: scriptPane
        ColumnLayout {
            spacing: 0

            KanteTabBar {
                objectName: "leftTabs"
                Layout.fillWidth: true
                accessibleName: work.texts.t("layout.leftTabs")
                model: [work.texts.t("layout.tabScenes"), work.texts.t("layout.tabText")]
                currentIndex: work.leftTab === "scenes" ? 0 : 1
                onActivated: index => work.leftTab = work._leftTabs[index]
            }
            SceneList {
                visible: work.leftTab === "scenes"
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: Kirigami.Units.smallSpacing
                texts: work.texts
                controller: work.controller
            }
            ScriptPanel {
                id: scriptPanel
                visible: work.leftTab === "text"
                Layout.fillWidth: true
                Layout.fillHeight: true
                texts: work.texts
                controller: work.controller
                scene: work.sceneOnView
                onEditRequested: (kind, id) => work.projectEntryRequested(kind, id)
                lines: work.controller.scriptJson ? JSON.parse(work.controller.scriptJson) : []
                onChipClicked: (kind, target, index) => work.controller.showLink(kind, target, index)
                onPlanRequested: work.revealPlan()
                onImportRequested: work.scriptImportRequested()
                onScreenplayRequested: work.screenplayRequested()
                Component.onCompleted: work._script = scriptPanel
                Component.onDestruction: if (work._script === scriptPanel) work._script = null
            }
        }
    }
    Component {
        id: shotPane
        ShotPanel {
            id: shotPanel
            texts: work.texts
            controller: work.controller
            shot: work.shot
            scene: work.sceneOnView
            view: work.shotView
            order: work.shotOrder
            descriptionOpen: work.shotDescription
            onViewPicked: v => work.shotView = v
            onOrderPicked: o => work.shotOrder = o
            Component.onCompleted: work._shot = shotPanel
            Component.onDestruction: if (work._shot === shotPanel) work._shot = null
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // The body: the plan, edge to edge, and the floating columns over it.
        Item {
            id: body
            Layout.fillWidth: true
            Layout.fillHeight: true
            enabled: !work.locked
            opacity: enabled ? 1 : KanteStyle.dimOpacity

            PlanArea {
                id: plan
                objectName: "plan"
                anchors.fill: parent
                tool: work.tool
                cameraViews: work.cameraViews
                toolHint: work.toolHint
                leftInset: work.focused ? 0 : scriptGrip.width + (work.scriptFolded ? 0 : work.scriptApplied)
                rightInset: work.focused ? 0 : shotGrip.width + (work.shotFolded ? 0 : work.shotApplied)
                           + work._fieldsTaken
                controlsInset: work.focused ? 0 : shotGrip.width + (work.shotFolded ? 0 : work.shotApplied)
                               + (work.fieldsShown ? work._fieldsWidthTaken : 0)
                gridShown: work.gridShown
                onGridToggled: shown => work.gridShown = shown
                lengthsShown: work.lengthsShown
                lengthsLocked: work.mode === "build"
                onLengthsToggled: shown => work.lengthsShown = shown
                onSelectToolRequested: work.selectToolRequested()
                onNewLocationRequested: (name, place) => work.newLocationRequested(name, place)
                texts: work.texts
                controller: work.controller
            }

            // The columns reach down to the timeline; the scale bar and the zoom cluster stand
            // between them (Q3-02). The shot column stays clear of the layers button (right).
            readonly property real colTop: Kirigami.Units.largeSpacing

            // The script column and its grip, at the left edge.
            KanteEdgeGrip {
                id: scriptGrip
                objectName: "scriptGrip"
                visible: !work.focused
                x: 0
                y: body.colTop
                edge: Qt.LeftEdge
                iconSource: "view-list-text"
                title: work.texts.t("toggle.script")
                expanded: !work.scriptFolded
                expandText: work.texts.t("layout.gripOpen")
                collapseText: work.texts.t("layout.gripFold")
                onToggled: work.fold("script", !work.scriptFolded)
            }
            KanteFloatingCard {
                id: scriptColumn
                objectName: "scriptColumn"
                visible: !work.focused && !work.scriptFolded
                x: scriptGrip.width
                y: body.colTop
                padding: 0
                width: work.scriptApplied
                height: Math.max(0, body.height - body.colTop)

                WheelStop {
                    anchors.fill: parent
                }
                Loader {
                    objectName: "scriptSlot"
                    anchors.fill: parent
                    // A pane wider than its column is cut, not drawn over the grip.
                    clip: true
                    sourceComponent: scriptPane
                }
            }
            KanteSplitHandle {
                id: scriptHandle
                objectName: "scriptHandle"
                visible: scriptColumn.visible
                x: scriptColumn.x + scriptColumn.width
                y: scriptColumn.y
                height: scriptColumn.height
                orientation: Qt.Horizontal
                accessibleName: work.texts.t("layout.splitScript")
                from: work.paneMin
                to: work._limit(work._shotTaken)
                value: work.scriptApplied
                defaultValue: work.paneDefault
                collapsible: true
                collapsed: work.scriptFolded
                onMoved: v => work.scriptWidth = v
                onCollapseToggled: folded => work.fold("script", folded)
            }

            // The shot column and its grip, at the right edge, below the layers button.
            KanteEdgeGrip {
                id: shotGrip
                objectName: "shotGrip"
                visible: !work.focused
                x: body.width - width
                y: shotColumn.y
                edge: Qt.RightEdge
                iconSource: "camera-video"
                title: work.texts.t("toggle.shot")
                expanded: !work.shotFolded
                expandText: work.texts.t("layout.gripOpen")
                collapseText: work.texts.t("layout.gripFold")
                onToggled: work.fold("shot", !work.shotFolded)
            }
            KanteFloatingCard {
                id: shotColumn
                objectName: "shotColumn"
                visible: !work.focused && !work.shotFolded
                x: shotGrip.x - width
                y: plan.topBand
                padding: 0
                width: work.shotApplied
                height: Math.max(0, body.height - y)

                WheelStop {
                    anchors.fill: parent
                }
                Loader {
                    objectName: "shotSlot"
                    anchors.fill: parent
                    // A pane wider than its column is cut, not drawn over the grip.
                    clip: true
                    sourceComponent: shotPane
                }
            }
            KanteSplitHandle {
                id: shotHandle
                objectName: "shotHandle"
                visible: shotColumn.visible
                x: shotColumn.x - width
                y: shotColumn.y
                height: shotColumn.height
                orientation: Qt.Horizontal
                inverted: true
                accessibleName: work.texts.t("layout.splitShot")
                from: work.paneMin
                to: work._limit(work._scriptTaken)
                value: work.shotApplied
                defaultValue: work.paneDefault
                collapsible: true
                collapsed: work.shotFolded
                onMoved: v => work.shotWidth = v
                onCollapseToggled: folded => work.fold("shot", folded)
            }

            // The fields of the selected shot, left of the shot column (D-71).
            KanteFloatingCard {
                id: fieldsColumn
                objectName: "fieldsColumn"
                visible: work.fieldsShown
                x: shotHandle.x - width
                y: shotColumn.y
                padding: 0
                width: work.fieldsWidth
                height: shotColumn.height

                WheelStop {
                    anchors.fill: parent
                }
                ShotFields {
                    id: fields
                    anchors.fill: parent
                    clip: true
                    texts: work.texts
                    controller: work.controller
                    shot: work.shot
                }
            }
        }

        // The divider sets the timeline's height; a double click folds it to its bar (D-71).
        KanteSplitHandle {
            id: timelineHandle
            objectName: "timelineHandle"
            Layout.fillWidth: true
            visible: work.timelineOn
            orientation: Qt.Vertical
            inverted: true
            accessibleName: work.texts.t("layout.splitTimeline")
            from: timeline.rowsMin
            to: work.timelineMax
            value: work.timelineApplied
            defaultValue: work.timelineDefault
            collapsible: true
            collapsed: work.timelineFolded
            onMoved: v => {
                work.timelineFolded = false
                work.timelineHeight = v
            }
            onCollapseToggled: folded => work.timelineFolded = folded
        }
        Timeline {
            id: timeline
            objectName: "timeline"
            enabled: !work.locked
            opacity: enabled ? 1 : KanteStyle.dimOpacity
            Layout.fillWidth: true
            Layout.preferredHeight: work.timelineApplied
            Layout.minimumHeight: work.timelineApplied
            Layout.maximumHeight: work.timelineApplied
            visible: work.timelineOn
            folded: work.timelineFolded
            texts: work.texts
            controller: work.controller
            voice: work.voice
            speak: work.speak
            allTracks: work.allTracks
            onSpeakToggled: on => work.speakToggled(on)
            onAllTracksToggled: on => work.allTracks = on
        }
    }

    // The controller draws the lengths; it keeps the choice over projects, the settings over restarts.
    onLengthsShownChanged: controller.setLengths(lengthsShown)
    Component.onCompleted: controller.setLengths(lengthsShown)

    // The widths and folds the handles set stay over a restart, like the working mode.
    Settings {
        id: store
        category: "layout"
        property real scriptWidth: Kirigami.Units.gridUnit * 20
        property real shotWidth: Kirigami.Units.gridUnit * 20
        property bool scriptFolded: false
        property bool shotFolded: false
        // Medium and Narrow: the columns start as grips (D-50).
        property bool scriptFoldedCompact: true
        property bool shotFoldedCompact: true
        // The plan's grid is drawn (D-48).
        property bool gridShown: true
        property bool lengthsShown: false
        property string leftTab: "text"
        // The shot list's view ("tiles", "table") and order ("cut", "shooting"), D-05.
        property string shotView: "tiles"
        property string shotOrder: "cut"
        property bool allTracks: false
        // The timeline's height and fold (D-71).
        property real timelineHeight: work.timelineDefault
        property bool timelineFolded: false
    }
}
