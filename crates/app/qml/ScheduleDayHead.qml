import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ScheduleData.js" as ScheduleData

// D-79: the line before a day: its number, date, unit and sums, and its menu. A day off or a
// travel day has no number but a pill, and warns of scenes left on it (N-02). The planned time
// holds the free lines' time, named apart.
//
//  Drehtag 3 · 17.03.2027 · Unit 1 · 4 Szenen · … · Drehzeit 9:00 · davon freie Zeilen 1:00 [⋮]
//  [Drehfrei] 18.03.2027 · Unit 1 · 1 Szenen                                              [⋮]
Item {
    id: head

    required property var texts
    /// The day as `scheduleJson` has it, without its strips, with its number `n`.
    required property var day

    readonly property bool shoot: day.kind === "shoot"

    readonly property string summary: {
        const date = ScheduleData.dateText(texts, day.date) || texts.t("schedule.noDate")
        const parts = shoot ? [texts.t("schedule.day", { n: day.number }), date] : [date]
        parts.push(texts.t("schedule.unitOf", { unit: day.unit }), texts.t("schedule.scenes", { n: day.scenes }))
        if (day.pages) {
            parts.push(texts.t("schedule.pages", { pages: day.pages }))
        }
        if (day.prestop) {
            parts.push(texts.t("schedule.prestop", { time: day.prestop }))
        }
        if (day.planned) {
            parts.push(texts.t("schedule.planned", { time: day.planned }))
        }
        if (day.free) {
            parts.push(texts.t("schedule.freeTime", { time: day.free }))
        }
        return parts.join(" · ")
    }

    /// Scenes left on a day without shooting, and those blocked on it whom its scenes need
    /// (N-51), a line each; empty for none.
    readonly property string warning: {
        const lines = []
        if (!shoot && day.scenes > 0) {
            lines.push(texts.t("schedule.scenesOn." + day.kind, { n: day.scenes }))
        }
        const blocked = ScheduleData.blockedText(texts, day.blocked)
        if (blocked) {
            lines.push(texts.t("schedule.blockedDay", { names: blocked }))
        }
        return lines.map(line => "✕ " + line).join("\n")
    }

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

        KantePill {
            objectName: "dayKind"
            visible: !head.shoot
            status: KantePill.State.Locked
            text: head.shoot ? "" : head.texts.t("schedule.kind." + head.day.kind)
        }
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
            Accessible.name: head.texts.t("schedule.dayMenu", { day: ScheduleData.dayName(head.texts, head.day) })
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
        text: head.warning
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: KanteStyle.negativeTextColor
        font: KanteStyle.smallFont
    }
}
