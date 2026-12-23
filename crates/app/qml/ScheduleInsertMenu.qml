import QtQuick
import QtQml
import QtQuick.Controls as QQC2
import Kante
import "ScheduleData.js" as ScheduleData

// N-02: "Zeile einfügen": the kinds of free lines, below them the project's kept ones, and the
// way to forget one. A kind asks for its words first; a kept line goes in as it is.
QQC2.Menu {
    id: inserter

    required property var texts
    /// The board (DrehplanView).
    required property var board
    /// Where the line goes: the day and the strip it stands before.
    property string day: ""
    property int at: 0

    readonly property var kinds: ["move", "break", "rebuild", "costume", "banner"]
    readonly property var templates: board.shown ? board.shown.templates : []

    /// The kept lines go in once the menu stands: their place counts the items before them.
    property bool built: false

    title: texts.t("schedule.insert")
    Component.onCompleted: built = true

    Instantiator {
        model: inserter.kinds
        delegate: KanteMenuItem {
            required property string modelData
            objectName: "insert." + modelData
            text: inserter.texts.t("schedule." + modelData) + "…"
            onTriggered: inserter.board.addLine(modelData, inserter.day, inserter.at)
        }
        onObjectAdded: (index, object) => inserter.insertItem(index, object)
        onObjectRemoved: (index, object) => inserter.removeItem(object)
    }
    QQC2.MenuSeparator {}
    // The kept lines stand here, after the kinds and this line.
    Instantiator {
        active: inserter.built
        model: inserter.templates.length
        delegate: KanteMenuItem {
            required property int index
            objectName: "template." + index
            text: ScheduleData.templateName(inserter.texts, inserter.templates[index])
            onTriggered: inserter.board.insertTemplate(index, inserter.day, inserter.at)
        }
        onObjectAdded: (index, object) => inserter.insertItem(inserter.kinds.length + 1 + index, object)
        onObjectRemoved: (index, object) => inserter.removeItem(object)
    }
    QQC2.Menu {
        id: forget
        objectName: "forgetTemplate"
        title: inserter.texts.t("schedule.forget")
        enabled: inserter.templates.length > 0

        KantePopupSkin { popup: forget }
        Instantiator {
            model: inserter.templates.length
            delegate: KanteMenuItem {
                required property int index
                objectName: "forget." + index
                text: ScheduleData.templateName(inserter.texts, inserter.templates[index])
                destructive: true
                onTriggered: inserter.board.forgetTemplate(index)
            }
            onObjectAdded: (index, object) => forget.insertItem(index, object)
            onObjectRemoved: (index, object) => forget.removeItem(object)
        }
    }

    // Last: the skin takes a place among the menu's items, and the kept lines are inserted by
    // their place.
    KantePopupSkin { popup: inserter }
}
