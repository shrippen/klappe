import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// Fields, lenses and filters that were deleted and can come back (LF-45): one row each, with a
// button that brings it back as `edit({ action: "restore", kind, key })`.
ColumnLayout {
    id: section

    required property var texts
    /// The deleted entries of `fromSetConfigJson`: `[{ kind, key, name }]`.
    property var gone: []

    signal edit(var action)

    visible: gone.length > 0
    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("set.gone") }

    Repeater {
        model: section.gone
        delegate: RowLayout {
            id: row

            required property var modelData

            objectName: "setGone_" + modelData.key
            Layout.fillWidth: true
            spacing: Kirigami.Units.largeSpacing

            QQC2.Label {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                elide: Text.ElideRight
                text: row.modelData.name + " (" + section.texts.t("set.gone." + row.modelData.kind) + ")"
            }
            KanteButton {
                objectName: "setRestore"
                text: section.texts.t("set.restore")
                Accessible.name: section.texts.t("set.restore") + ": " + row.modelData.name
                onClicked: section.edit({ action: "restore", kind: row.modelData.kind, key: row.modelData.key })
            }
        }
    }
}
