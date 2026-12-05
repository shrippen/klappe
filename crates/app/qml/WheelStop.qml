import QtQuick

// Lies under a floating column's content and takes the wheel the content leaves (a list at its
// end, empty ground): the plan behind the column must not zoom or move (owner, 05.12.2026).
MouseArea {
    acceptedButtons: Qt.NoButton
    onWheel: wheel => wheel.accepted = true
}
