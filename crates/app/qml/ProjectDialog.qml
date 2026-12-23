import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "ProjectData.js" as ProjectData

// The project (LH-01 to LH-03, D-08, D-21, D-57): scenes, scripted locations, locations and
// characters, and the settings.
//
//   ┌ Szenen │ Spielorte │ Drehorte │ Figuren │ Einstellungen │ Datenblatt │ Wörter ┐
//   │ 12 INT. SÄNGERSAAL – TAG        │ Szene bearbeiten      │
//   │ 13 EXT. HOF                     │ Nummer [ 12    ]      │
//   │                                 │ Szenenkopf [ …  ]     │
//   │ [ Neu… ]                        │ [ Übernehmen ]        │
//   └─────────────────────────────────┴───────────────────────┘
//
// The first four tabs show a list and its form; the fifth holds what is set once for the
// project: its title and folder, shot numbers, the VFX checklist, the script setup and the
// format checks. The
// dialog is as high as its content but at most the window less margins; taller, the content scrolls and the Close
// button stays.
//
// The list on the left picks, the form on the right changes: no dialog opens over this one,
// and a question (a change that alters the script, a delete) stands in the form. A dialog and
// not a fourth column of the main window (E-14): the work area keeps its room, and the lists
// are used in short visits. What the service refuses (a location with scenes, a character in
// a plan) shows as its message in the form.
Item {
    id: root

    required property var texts
    required property var controller

    readonly property var numberings: project.numberings || []

    readonly property var places: project.places || []

    // The setup shown while no project is open.
    readonly property var noScript: ({ language: "", words: "local", paper: "a4", contd_after_action: false, line_slack: "off",
                                       scene_numbering: "locked", first_scene: 1,
                                       scene_continued: "on", locked_pages: false })

    // The folder shown while no project is open.
    readonly property var noFolder: ({ path: "", short: "", url: "", draft: false, matches: true })

    readonly property var project: ProjectData.of(controller.projectJson)

    // The kinds, in the order of the tabs.
    readonly property var kinds: ["scene", "place", "location", "character"]

    // The dialog is wider than Kante's Large step (48 units): the tabs with their counts
    // stand whole and the form keeps its room.
    readonly property real dialogUnits: 64

    // The width of a list, in grid units (about the four list tabs side by side); the form
    // takes the rest.
    readonly property real listUnits: 24

    // The share of the window the dialog may take; the rest is its margin.
    readonly property real windowShare: 0.9

    // The tab of the settings, after the lists.
    readonly property int settingsTab: kinds.length

    // The tab of the data from the set, after the settings.
    readonly property int setTab: settingsTab + 1

    // The tab of the project's own words (K-24), the last.
    readonly property int wordsTab: setTab + 1

    // A location made from the plan's empty state (D-21) goes to this scripted location, or to
    // the scene on view when `""`.
    property bool assigning: false
    property string assignPlace: ""
    // What the place's form held, unsaved, when it asked: `{ name, variants }`; the place's own
    // when null.
    property var assignEdit: null

    // The new location was asked for from the form of a scripted location: the dialog stays
    // and shows that place afterwards (D-57), where the plan's empty state closes it.
    property bool assignStays: false

    // The form is for a new entry, not for the selected one.
    property bool adding: false

    function open() {
        dialog.open()
    }

    // Opens on the scene or the character `id` of `kind`, from a card in the script.
    function openAt(kind, id) {
        dialog.open()
        tabs.currentIndex = kinds.indexOf(kind)
        listOf(kind).currentId = id
        adding = false
    }

    // Opens the form for a new location named `name`; once it is added, it becomes the
    // location of the scripted location `place`, or of the scene on view when `place` is empty.
    function openNewLocation(name, place) {
        dialog.open()
        tabs.currentIndex = kinds.indexOf("location")
        add(locationList, locationForm)
        locationForm.preset(name, controller.newVenue(place))
        assigning = true
        assignPlace = place
        assignEdit = null
        assignStays = false
    }

    // Starts a new location for the scripted location `place` from its own form, whose
    // unsaved `edit` the place keeps.
    function newLocationFor(name, place, edit) {
        openNewLocation(name, place)
        assignEdit = edit
        assignStays = true
    }

    // Gives the location `id` that was just added to what asked for it, and closes the dialog.
    function assignNew(id) {
        assigning = false
        // An edit answers true, not the id of a new location.
        if (typeof id !== "string") {
            return
        }
        const place = places.find(p => p.id === assignPlace)
        const done = place
            ? controller.editPlace(place.id, (assignEdit || place).name, JSON.stringify((assignEdit || place).variants), id, (assignEdit || place).group)
            : controller.shootSceneAt(id)
        if (done && assignStays) {
            tabs.currentIndex = kinds.indexOf("place")
            placeList.currentId = assignPlace
            return
        }
        if (done) {
            dialog.close()
        }
    }

    function listOf(kind) {
        return [sceneList, placeList, locationList, characterList][kinds.indexOf(kind)]
    }

    implicitWidth: 0
    implicitHeight: 0

    KanteDialog {
        id: dialog
        objectName: "dialog"

        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        modal: true
        width: Math.min(Kirigami.Units.gridUnit * root.dialogUnits, QQC2.Overlay.overlay.width * root.windowShare)
        // Capped to the window; the content scrolls, the buttons stay (D-57).
        height: Math.min(implicitHeight, QQC2.Overlay.overlay.height * root.windowShare)
        title: root.texts.t("project.title")
        standardButtons: QQC2.Dialog.Close
        rejectText: root.texts.t("project.close")

        onAboutToShow: {
            root.controller.clearStatus()
            root.adding = false
            root.assigning = false
            sceneList.currentId = root.controller.sceneId
            placeList.currentId = ""
            locationList.currentId = ""
            characterList.currentId = ""
            // The scene on view may be the one shown last: what was typed then is dropped.
            sceneForm.reset()
            sceneForm.fill()
            tabs.currentIndex = 0
        }

        QQC2.ScrollView {
            id: scroll
            anchors.fill: parent
            contentWidth: availableWidth

            ColumnLayout {
                width: scroll.availableWidth
                spacing: Kirigami.Units.largeSpacing

                KanteTabBar {
                    id: tabs
                    objectName: "tabs"
                    Layout.fillWidth: true
                    model: [
                        root.texts.t("project.scenes"),
                        root.texts.t("project.places"),
                        root.texts.t("project.locations"),
                        root.texts.t("project.characters"),
                        root.texts.t("project.settings"),
                        root.texts.t("project.set"),
                        root.texts.t("project.words")
                    ]
                    counts: [
                        String(root.project.scenes.length),
                        String(root.places.length),
                        String(root.project.locations.length),
                        String(root.project.characters.length),
                        "",
                        "",
                        ""
                    ]
                    onActivated: index => {
                        currentIndex = index
                        root.adding = false
                        root.assigning = false
                    }
                }

                // A list and its form.
                RowLayout {
                    Layout.fillWidth: true
                    visible: tabs.currentIndex < root.settingsTab
                    spacing: Kirigami.Units.largeSpacing

                    ColumnLayout {
                        Layout.preferredWidth: Kirigami.Units.gridUnit * root.listUnits
                        Layout.minimumWidth: Kirigami.Units.gridUnit * root.listUnits
                        Layout.maximumWidth: Kirigami.Units.gridUnit * root.listUnits
                        Layout.alignment: Qt.AlignTop

                        StackLayout {
                            Layout.fillWidth: true
                            // Grows when the names under the characters need more room.
                            Layout.preferredHeight: Math.max(Kirigami.Units.gridUnit * 20,
                                characterColumn.implicitHeight)
                            currentIndex: tabs.currentIndex

                            ManageList {
                                id: sceneList
                                objectName: "sceneList"
                                texts: root.texts
                                kind: "scene"
                                items: root.project.scenes
                                onAddRequested: root.add(sceneList, sceneForm)
                                onCurrentIdChanged: root.adding = false
                            }
                            ManageList {
                                id: placeList
                                objectName: "placeList"
                                texts: root.texts
                                kind: "place"
                                items: root.places
                                onCurrentIdChanged: root.adding = false
                            }
                            ManageList {
                                id: locationList
                                objectName: "locationList"
                                texts: root.texts
                                kind: "location"
                                items: root.project.locations
                                onAddRequested: root.add(locationList, locationForm)
                                onCurrentIdChanged: root.adding = false
                            }
                            // The characters, and under them the names that are none (DB-50).
                            ColumnLayout {
                                id: characterColumn
                                spacing: Kirigami.Units.largeSpacing

                                ManageList {
                                    id: characterList
                                    objectName: "characterList"
                                    Layout.fillWidth: true
                                    Layout.fillHeight: true
                                    texts: root.texts
                                    kind: "character"
                                    items: root.project.characters
                                    onAddRequested: root.add(characterList, characterForm)
                                    onCurrentIdChanged: root.adding = false
                                }
                                NotFigures {
                                    objectName: "notFigures"
                                    Layout.fillWidth: true
                                    texts: root.texts
                                    controller: root.controller
                                    names: root.project.not_figures || []
                                }
                            }
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignTop
                        spacing: Kirigami.Units.smallSpacing

                        QQC2.Label {
                            objectName: "pick"
                            Layout.fillWidth: true
                            visible: tabs.currentIndex < root.settingsTab
                                && !root.adding && root.listOf(root.kinds[tabs.currentIndex]).current === null
                            wrapMode: Text.Wrap
                            color: KanteStyle.mutedTextColor
                            text: root.texts.t("project.pick")
                        }

                        SceneEditor {
                            id: sceneForm
                            objectName: "sceneForm"
                            Layout.fillWidth: true
                            visible: tabs.currentIndex === 0 && (root.adding || sceneList.current !== null)
                            texts: root.texts
                            controller: root.controller
                            locations: root.project.locations
                            places: root.places
                            item: root.adding ? null : sceneList.current
                            onDone: root.finished(sceneList)
                            onShowRequested: id => {
                                if (root.controller.selectScene(id)) {
                                    dialog.close()
                                }
                            }
                        }
                        PlaceEditor {
                            id: placeForm
                            objectName: "placeForm"
                            Layout.fillWidth: true
                            visible: tabs.currentIndex === 1 && placeList.current !== null
                            texts: root.texts
                            controller: root.controller
                            locations: root.project.locations
                            item: placeList.current
                            onNewLocationRequested: (name, edit) => root.newLocationFor(name, placeList.current.id, edit)
                            onDone: root.finished(placeList)
                        }
                        LocationEditor {
                            id: locationForm
                            objectName: "locationForm"
                            Layout.fillWidth: true
                            visible: tabs.currentIndex === 2 && (root.adding || locationList.current !== null)
                            texts: root.texts
                            controller: root.controller
                            item: root.adding ? null : locationList.current
                            onPlaceRequested: id => root.openAt("place", id)
                            onDone: result => {
                                root.finished(locationList)
                                if (root.assigning) {
                                    root.assignNew(result)
                                }
                            }
                        }
                        CharacterEditor {
                            id: characterForm
                            objectName: "characterForm"
                            Layout.fillWidth: true
                            visible: tabs.currentIndex === 3 && (root.adding || characterList.current !== null)
                            texts: root.texts
                            controller: root.controller
                            characters: root.project.characters
                            item: root.adding ? null : characterList.current
                            onDone: root.finished(characterList)
                        }
                    }
                }

                // The data from the set and what Klappe sets for the phones (E-19 to E-23).
                SetSheet {
                    objectName: "setSheet"
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === root.setTab
                    texts: root.texts
                    controller: root.controller
                }

                WordsForm {
                    objectName: "wordsForm"
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === root.wordsTab
                    texts: root.texts
                    controller: root.controller
                    words: root.project.words || ({})
                }

                // What is set once for the project (D-57).
                ColumnLayout {
                    objectName: "settings"
                    Layout.fillWidth: true
                    visible: tabs.currentIndex === root.settingsTab
                    spacing: Kirigami.Units.largeSpacing

                    // The title and the folder (D-67).
                    ProjectFolderForm {
                        objectName: "projectFolder"
                        Layout.fillWidth: true
                        texts: root.texts
                        controller: root.controller
                        title: root.controller.title
                        folder: root.project.folder || root.noFolder
                    }

                    // The sync with a server (D-73).
                    SyncForm {
                        objectName: "syncForm"
                        Layout.fillWidth: true
                        texts: root.texts
                        controller: root.controller
                        title: root.controller.title
                    }

                    // How new shots are numbered (LH-76): one scheme per project.
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: Kirigami.Units.smallSpacing

                        KanteSectionLabel { text: root.texts.t("project.numbering") }
                        KanteComboBox {
                            id: numberingBox
                            objectName: "numberingBox"
                            Layout.fillWidth: true
                            Accessible.name: root.texts.t("project.numbering")
                            textRole: "text"
                            valueRole: "value"
                            model: root.numberings.map(n => ({ value: n, text: root.texts.t("numbering." + n) }))
                            currentIndex: root.numberings.indexOf(root.project.numbering)
                            onActivated: {
                                if (!root.controller.setNumbering(String(currentValue))) {
                                    currentIndex = root.numberings.indexOf(root.project.numbering)
                                }
                            }
                        }
                        QQC2.Label {
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            color: KanteStyle.mutedTextColor
                            text: root.texts.t("project.numberingHint")
                        }
                    }

                    // The points each shot picks its VFX needs from (LH-125).
                    VfxPoints {
                        objectName: "vfxPoints"
                        Layout.fillWidth: true
                        texts: root.texts
                        controller: root.controller
                        points: root.project.vfx || []
                    }

                    // How the screenplay is paged and numbered (DN-05, DB-31, DB-33).
                    ScriptSetupForm {
                        objectName: "scriptSetup"
                        Layout.fillWidth: true
                        texts: root.texts
                        controller: root.controller
                        script: root.project.script || root.noScript
                        papers: (root.project.papers || []).filter(p => (root.project.script_papers || []).includes(p.id))
                    }

                    // Which format problems are looked for (K-23).
                    FormatChecksForm {
                        objectName: "formatChecks"
                        Layout.fillWidth: true
                        texts: root.texts
                        controller: root.controller
                        checks: root.project.format_checks || ({})
                    }
                }
            }
        }
    }

    // A form for a new entry; the selection steps aside.
    function add(list, form) {
        list.currentId = ""
        adding = true
        form.fill()
        form.reset()
    }

    // A change or a delete went through: the selection that is gone ends, the form for a new
    // entry closes. An edited entry stays selected, shown with what was saved.
    function finished(list) {
        adding = false
        if (list.current === null) {
            list.currentId = ""
        }
    }
}
