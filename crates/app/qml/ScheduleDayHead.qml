import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ScheduleData.js" as ScheduleData

// D-79: the line before a shooting day: its number, date, unit and sums, and its menu.
//
//  Drehtag 3 · 17.03.2027 · Unit 1 · 4 Szenen · 3 2/8 Seiten · Vorstopp 4:10 · Drehzeit 9:00 · Komparsen 12  [⋮]
Item {
    id: head

    required property var texts
    /// The day as `scheduleJson` has it, without its strips, with its number `n`.
    required property var day

    readonly property string summary: {
        const parts = [texts.t("schedule.day", { n: day.n }), dateText(day.date),
                       texts.t("schedule.unitOf", { unit: day.unit }),
                       texts.t("schedule.scenes", { n: day.scenes })]
        if (day.pages) {
            parts.push(texts.t("schedule.pages", { pages: day.pages }))
        }
        if (day.prestop) {
            parts.push(texts.t("schedule.prestop", { time: day.prestop }))
        }
        if (day.planned) {
            parts.push(texts.t("schedule.planned", { time: day.planned }))
        }
        if (day.extras > 0) {
            parts.push(texts.t("schedule.extras", { n: day.extras }))
        }
        return parts.join(" · ")
    }

    /// Those blocked on the day whom its scenes need (N-51); empty for none.
    readonly property string warning: ScheduleData.blockedText(texts, day.blocked)

    /// The menu button was clicked.
    signal menuRequested(Item at)

    // `2027-03-15` in the surface's language; a day without one says so.
    function dateText(date) {
        if (!date) {
            return texts.t("schedule.noDate")
        }
        const [year, month, of] = date.split("-").map(Number)
        return Qt.formatDate(new Date(year, month - 1, of), texts.t("version.dateFormat"))
    }

    implicitHeight: line.implicitHeight + Kirigami.Units.largeSpacing + (note.visible ? note.implicitHeight : 0)

    RowLayout {
        id: line
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: note.visible ? note.top : parent.bottom
        spacing: Kirigami.Units.smallSpacing

        KanteSectionLabel {
            objectName: "summary"
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: head.summary
        }
        KanteToolButton {
            id: button
            objectName: "dayMenu"
            text: "⋮"
            Accessible.name: head.texts.t("schedule.dayMenu", { n: head.day.n })
            onClicked: head.menuRequested(button)
        }
    }
    Text {
        id: note
        objectName: "blockedNote"
        visible: head.warning !== ""
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        text: "✕ " + head.texts.t("schedule.blockedDay", { names: head.warning })
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: KanteStyle.negativeTextColor
        font: KanteStyle.smallFont
    }
}
