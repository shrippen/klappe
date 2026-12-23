import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import "ListRows.js" as ListRows

// N-03: every scene in the order of the book, its shooting day beside it. Only to look and to
// jump: a click or Space picks the scene, Enter or a double click shows it on the board.
//
//  Drehtag 2        ▇ 1  INT TAG  SAAL      1 3/8
//  nicht disponiert ▇ 2  EXT TAG  HOF       3/8
KanteListView {
    id: list

    required property var texts
    required property var controller

    signal picked(string scene)
    signal jumped(string scene)

    // Fills the list with `rows` (ScheduleData.bookRows).
    function fill(rows) {
        ListRows.follow(entries, rows)
    }

    // The focus `by` rows from `from`.
    function step(from, by) {
        const to = from + by
        if (to < 0 || to >= entries.count) {
            return
        }
        positionViewAtIndex(to, ListView.Contain)
        forceLayout()
        itemAtIndex(to)?.forceActiveFocus()
    }

    model: ListModel { id: entries }
    spacing: Kirigami.Units.smallSpacing / 2
    reuseItems: false

    delegate: FocusScope {
        id: entry

        required property string key
        required property string day
        required property string payload
        required property int index

        readonly property var info: JSON.parse(payload)

        objectName: "book." + info.scene
        width: ListView.view.rowWidth
        implicitHeight: line.implicitHeight
        height: implicitHeight
        activeFocusOnTab: true
        Accessible.role: Accessible.ListItem
        Accessible.name: dayLabel.text + ", " + strip.description

        Keys.onShortcutOverride: event => event.accepted = [Qt.Key_Up, Qt.Key_Down, Qt.Key_Space,
                                                            Qt.Key_Return, Qt.Key_Enter].includes(event.key)
        Keys.onUpPressed: list.step(index, -1)
        Keys.onDownPressed: list.step(index, 1)
        Keys.onSpacePressed: list.picked(info.scene)
        Keys.onReturnPressed: list.jumped(info.scene)
        Keys.onEnterPressed: list.jumped(info.scene)

        RowLayout {
            id: line
            width: parent.width
            spacing: Kirigami.Units.smallSpacing

            QQC2.Label {
                id: dayLabel
                objectName: "bookDay"
                Layout.preferredWidth: Kirigami.Units.gridUnit * 8
                wrapMode: Text.Wrap
                color: entry.day === "" ? KanteStyle.mutedTextColor : KanteStyle.textColor
                text: entry.info.dayName
            }
            ScheduleStrip {
                id: strip
                Layout.fillWidth: true
                texts: list.texts
                info: entry.info
                current: entry.info.scene === list.controller.sceneId

                Rectangle {
                    anchors.fill: parent
                    visible: entry.activeFocus
                    color: "transparent"
                    border.width: 2
                    border.color: KanteStyle.focusColor
                }
                MouseArea {
                    anchors.fill: parent
                    onClicked: {
                        entry.forceActiveFocus()
                        list.picked(entry.info.scene)
                    }
                    onDoubleClicked: list.jumped(entry.info.scene)
                }
            }
        }
    }
}
