import QtQuick
import QtQuick.Dialogs

// The app's folder dialog; see AppFileDialog for why it activates `returnTo` when it closes
// (Q1-19).
FolderDialog {
    property var returnTo: parentWindow

    onVisibleChanged: {
        if (!visible && returnTo) {
            returnTo.requestActivate()
        }
    }
}
