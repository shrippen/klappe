import QtQuick

// The reports (DB-61): the actions of the export menu and the palette. `dialog` is the
// export dialog that asks for the file.
Item {
    id: reports

    required property var texts
    required property var controller
    required property var dialog
    /// How many versions are locked; the revisions report needs one.
    property int versions: 0

    readonly property alias scenes: actScenes
    readonly property alias places: actPlaces
    readonly property alias cast: actCast
    readonly property alias extract: actExtract
    readonly property alias contacts: actContacts
    readonly property alias statistics: actStatistics
    readonly property alias dialogue: actDialogue
    readonly property alias notes: actNotes
    readonly property alias revisions: actRevisions
    readonly property alias elements: actElements
    /// In the order of the palette.
    readonly property var actions: [actScenes, actPlaces, actCast, actExtract, actContacts, actStatistics, actDialogue, actNotes, actRevisions, actElements]

    visible: false
    width: 0
    height: 0

    CommandAction {
        id: actScenes
        cmd: "report.szenen"
        group: "export"
        text: reports.texts.t("report.szenen")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("szenen")
    }
    CommandAction {
        id: actPlaces
        cmd: "report.spielorte"
        group: "export"
        text: reports.texts.t("report.spielorte")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("spielorte")
    }
    CommandAction {
        id: actCast
        cmd: "report.figuren"
        group: "export"
        text: reports.texts.t("report.figuren")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("figuren")
    }
    CommandAction {
        id: actExtract
        cmd: "report.auszug"
        group: "export"
        text: reports.texts.t("report.auszug")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("auszug")
    }
    CommandAction {
        id: actContacts
        cmd: "report.kontakte"
        group: "export"
        text: reports.texts.t("report.kontakte")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("kontakte")
    }
    CommandAction {
        id: actStatistics
        cmd: "report.statistik"
        group: "export"
        text: reports.texts.t("report.statistik")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("statistik")
    }
    // DB-52: the character is chosen first, then the file.
    CommandAction {
        id: actDialogue
        cmd: "report.dialog"
        group: "export"
        text: reports.texts.t("report.dialog")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("dialog")
    }
    // K-80: every note and synopsis with scene and page.
    CommandAction {
        id: actNotes
        cmd: "report.notizen"
        group: "export"
        text: reports.texts.t("report.notizen")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("notizen")
    }
    // K-53: the scenes changed since the last locked version; none without one.
    CommandAction {
        id: actRevisions
        cmd: "report.revisionen"
        group: "export"
        text: reports.texts.t("report.revisionen")
        enabled: reports.controller.loaded && reports.versions > 0
        onTriggered: reports.dialog.requestReport("revisionen")
    }
    // K-70: every element with the scenes and pages that need it.
    CommandAction {
        id: actElements
        cmd: "report.elemente"
        group: "export"
        text: reports.texts.t("report.elemente")
        enabled: reports.controller.loaded
        onTriggered: reports.dialog.requestReport("elemente")
    }
}
