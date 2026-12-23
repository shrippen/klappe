import QtQuick
import QtQml
import QtQuick.Controls as QQC2
import Kante
import "ScheduleData.js" as ScheduleData

// D-79: the menus of a strip and of a day: all a drag does, and what else they allow.
Item {
    id: menus

    required property var texts
    /// The board (DrehplanView).
    required property var board

    property var source: null
    property var day: null
    readonly property var days: board.days

    function forStrip(source, at) {
        menus.source = source
        stripMenu.popup(at, 0, at.height)
    }

    function forDay(day, at) {
        menus.day = day
        dayMenu.popup(at, 0, at.height)
    }

    readonly property bool placed: source !== null && source.day !== ""
    readonly property bool isScene: source !== null && source.kind === "scene"

    QQC2.Menu {
        id: stripMenu
        objectName: "stripMenu"

        KantePopupSkin { popup: stripMenu }

        QQC2.Menu {
            id: toDay
            objectName: "toDay"
            title: menus.texts.t("schedule.toDay")
            enabled: menus.days.length > 0

            KantePopupSkin { popup: toDay }
            Instantiator {
                model: menus.days.length
                delegate: KanteMenuItem {
                    required property int index
                    objectName: "toDay." + index
                    text: ScheduleData.dayName(menus.texts, menus.days[index])
                    onTriggered: menus.board.sendTo(menus.source, index)
                }
                onObjectAdded: (index, object) => toDay.insertItem(index, object)
                onObjectRemoved: (index, object) => toDay.removeItem(object)
            }
        }
        KanteMenuItem {
            objectName: "up"
            text: menus.texts.t("schedule.up")
            shortcutText: "Alt+↑"
            enabled: menus.placed
            onTriggered: menus.board.nudge(menus.source, -1)
        }
        KanteMenuItem {
            objectName: "down"
            text: menus.texts.t("schedule.down")
            shortcutText: "Alt+↓"
            enabled: menus.placed
            onTriggered: menus.board.nudge(menus.source, 1)
        }
        KanteMenuItem {
            objectName: "unschedule"
            text: menus.texts.t(menus.isScene ? "schedule.unschedule" : "schedule.removeStrip")
            shortcutText: menus.texts.t("schedule.delKey")
            enabled: menus.placed
            onTriggered: menus.board.removeKeyed(menus.source)
        }
        QQC2.MenuSeparator {}
        KanteMenuItem {
            objectName: "editLine"
            text: menus.texts.t("schedule.editRow")
            enabled: menus.placed && !menus.isScene
            onTriggered: menus.board.editLine(menus.source)
        }
        KanteMenuItem {
            objectName: "remember"
            text: menus.texts.t("schedule.remember")
            enabled: menus.placed && !menus.isScene
            onTriggered: menus.board.remember(menus.source)
        }
        ScheduleInsertMenu {
            objectName: "insertStrip"
            texts: menus.texts
            board: menus.board
            enabled: menus.placed
            day: menus.placed ? menus.source.day : ""
            at: menus.placed ? menus.source.at + 1 : 0
        }
    }

    QQC2.Menu {
        id: dayMenu
        objectName: "dayMenuPopup"

        KantePopupSkin { popup: dayMenu }
        KanteMenuItem {
            objectName: "editDay"
            text: menus.texts.t("schedule.editDay")
            onTriggered: menus.board.editDay(menus.day)
        }
        ScheduleInsertMenu {
            objectName: "insertDay"
            texts: menus.texts
            board: menus.board
            day: menus.day ? menus.day.id : ""
            at: menus.day ? menus.board.lengthOf(menus.day.id) : 0
        }
        QQC2.MenuSeparator {}
        KanteMenuItem {
            objectName: "dayUp"
            text: menus.texts.t("schedule.dayUp")
            enabled: menus.day !== null && menus.day.n > 1
            onTriggered: menus.board.moveDay(menus.day.id, menus.day.n - 2)
        }
        KanteMenuItem {
            objectName: "dayDown"
            text: menus.texts.t("schedule.dayDown")
            enabled: menus.day !== null && menus.day.n < menus.days.length
            onTriggered: menus.board.moveDay(menus.day.id, menus.day.n)
        }
        KanteMenuItem {
            objectName: "removeDay"
            text: menus.texts.t("schedule.removeDay")
            destructive: true
            onTriggered: menus.board.removeDay(menus.day.id)
        }
    }
}
