import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// A list of named entries of the team (agencies, distribution lists) with a button that asks for
// a form to make one.
ColumnLayout {
    id: list

    required property var texts
    /// `{ id, name }` each.
    property var rows: []
    property string currentId: ""
    /// What the objectName of a row starts with, e.g. "agency.".
    property string prefix: ""
    property string emptyText: ""

    signal picked(string id)
    signal newRequested()

    spacing: Kirigami.Units.smallSpacing

    KanteListView {
        objectName: "namedRows"
        Layout.fillWidth: true
        Layout.fillHeight: true
        clip: true
        model: list.rows
        delegate: KanteListRow {
            required property var modelData
            objectName: list.prefix + modelData.id
            width: ListView.view.rowWidth
            density: KanteListRow.Density.Compact
            text: modelData.name
            selected: modelData.id === list.currentId
            onClicked: list.picked(modelData.id)
        }
    }

    QQC2.Label {
        objectName: "emptyList"
        visible: list.rows.length === 0
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: list.emptyText
    }

    KanteButton {
        objectName: "newEntry"
        text: list.texts.t("project.add")
        onClicked: list.newRequested()
    }
}
