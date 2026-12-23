import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// D-26, N-54 (planung/DESIGN.md): the team module (the module bar, Ctrl+6): the persons, their
// agencies and the distribution lists as three tabs.
//
//  ┌ [Personen] [Agenturen] [Verteiler] ───────────────┐
//  │ list                │ form                       │
//  └─────────────────────┴────────────────────────────┘
ColumnLayout {
    id: view

    required property var texts
    required property var controller

    /// The persons' tab: the person its form shows, and whether it makes a new one.
    property alias personId: persons.personId
    property alias creating: persons.creating

    function pick(id) {
        persons.pick(id)
    }

    spacing: 0

    KanteTabBar {
        id: tabs
        objectName: "teamTabs"
        Layout.fillWidth: true
        Layout.margins: Kirigami.Units.smallSpacing
        accessibleName: view.texts.t("team.tabs")
        model: [view.texts.t("team.persons"), view.texts.t("team.agencies"), view.texts.t("team.lists")]
    }

    TeamPersons {
        id: persons
        objectName: "teamPersons"
        visible: tabs.currentIndex === 0
        Layout.fillWidth: true
        Layout.fillHeight: true
        texts: view.texts
        controller: view.controller
    }
    AgencyView {
        objectName: "agencyView"
        visible: tabs.currentIndex === 1
        Layout.fillWidth: true
        Layout.fillHeight: true
        texts: view.texts
        controller: view.controller
    }
    MailingView {
        objectName: "mailingView"
        visible: tabs.currentIndex === 2
        Layout.fillWidth: true
        Layout.fillHeight: true
        texts: view.texts
        controller: view.controller
    }
}
