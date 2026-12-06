import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante
import "MaterialData.js" as MaterialData

// D-68: the left column of the material module. The sources with their counts and "Read again",
// "Add source…", and below them the filter tree of the source in view: all, the shooting days,
// the scenes with material, then not assigned, reject and the suggestions.
//
//  ┌ QUELLEN ───────────────────┐
//  │ Karte A     [Neu einlesen] │
//  │ Aufnahmen: 12 · Fehlend: 1 │
//  │ [ Quelle hinzufügen … ]    │
//  │ AUSWAHL                    │
//  │ Alle                    12 │
//  │ DREHTAG                    │
//  │ 2026-05-01               8 │
//  │ Nicht zugeordnet         4 │
//  └────────────────────────────┘
ColumnLayout {
    id: column

    required property var texts
    required property var controller
    /// The id of the source being read; "" for none.
    property string busy: ""
    /// The key of the filter chosen.
    property string filterKey: "all"

    readonly property var material: MaterialData.of(controller.materialJson)

    /// A source was clicked.
    signal sourcePicked(string id)
    /// "Read again" of a source was clicked.
    signal rescanRequested(string id)
    /// "Add source…" was clicked.
    signal addRequested()
    /// A filter was clicked.
    signal filterPicked(string key)

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: column.texts.t("material.sources"); rule: true; Layout.fillWidth: true }

    Repeater {
        model: column.material.sources

        KanteListRow {
            id: row
            required property var modelData
            objectName: "source." + modelData.id
            Layout.fillWidth: true
            text: modelData.name
            subtitle: (modelData.path === null ? column.texts.t("material.notHere") + " · " : "") + modelData.counts
            selected: modelData.id === column.material.current
            onClicked: column.sourcePicked(modelData.id)

            trailing: KanteBusyIndicator {
                running: column.busy === row.modelData.id
                visible: running
                width: Kirigami.Units.iconSizes.small
                height: Kirigami.Units.iconSizes.small
            }
        }
    }

    // Below the list, not in each row: a narrow column keeps the counts of a source readable.
    Flow {
        Layout.fillWidth: true
        spacing: Kirigami.Units.smallSpacing

        KanteButton {
            objectName: "addSource"
            text: column.texts.t("material.add")
            enabled: column.busy === ""
            onClicked: column.addRequested()
        }
        KanteButton {
            objectName: "rescan"
            readonly property var source: column.material.sources.find(s => s.id === column.material.current)
            visible: source !== undefined
            text: column.texts.t("material.rescan")
            enabled: source !== undefined && source.path !== null && column.busy === ""
            onClicked: column.rescanRequested(column.material.current)
        }
    }

    KanteSectionLabel {
        visible: column.material.sources.length > 0
        text: column.texts.t("material.filters")
        rule: true
        Layout.fillWidth: true
        Layout.topMargin: Kirigami.Units.largeSpacing
    }

    ListView {
        id: filters
        objectName: "filterRows"
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        model: column.material.filters
        QQC2.ScrollBar.vertical: QQC2.ScrollBar {}
        section.property: "group"
        section.delegate: KanteSectionLabel {
            required property string section
            // The first and the last group have no name of their own; the list sets `visible`
            // itself, so they take no height.
            readonly property bool named: section === "day" || section === "scene"
            width: ListView.view.width
            height: named ? implicitHeight : 0
            topPadding: Kirigami.Units.smallSpacing
            text: named ? column.texts.t("material.group." + section) : ""
        }
        delegate: KanteListRow {
            required property var modelData
            objectName: "filter." + modelData.key
            width: ListView.view.width
            density: KanteListRow.Density.Compact
            text: modelData.label
            count: String(modelData.count)
            selected: modelData.key === column.filterKey
            onClicked: column.filterPicked(modelData.key)
        }
    }
}
