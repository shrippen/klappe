import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The shooting days of the data from the set (LF-45): name, date, takes, splats and the points
// still open (LF-51), and a note for each file of the phones that could not be read.
ColumnLayout {
    id: section

    required property var texts
    /// `fromSetJson` parsed (`SetData.view`).
    property var view: ({ present: false, days: [], faults: [] })

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: section.texts.t("set.days") }

    Repeater {
        model: section.view.faults
        delegate: KanteCallout {
            required property var modelData

            objectName: "setFault"
            Layout.fillWidth: true
            kind: KanteCallout.Kind.Warn
            text: modelData.text
        }
    }

    Repeater {
        model: section.view.days
        delegate: ColumnLayout {
            id: day

            required property var modelData

            objectName: "setDay"
            Layout.fillWidth: true
            spacing: 0

            QQC2.Label {
                objectName: "setDayName"
                Layout.fillWidth: true
                font.bold: true
                elide: Text.ElideRight
                text: day.modelData.name
            }
            QQC2.Label {
                objectName: "setDayLine"
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                color: KanteStyle.mutedTextColor
                text: section.texts.t("set.dayLine", {
                    date: day.modelData.date,
                    takes: day.modelData.takes,
                    splats: day.modelData.splats,
                    open: day.modelData.open_points
                })
            }
        }
    }

    QQC2.Label {
        objectName: "setNone"
        Layout.fillWidth: true
        visible: section.view.days.length === 0
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: section.texts.t(section.view.present ? "set.noDays" : "set.none")
    }
}
