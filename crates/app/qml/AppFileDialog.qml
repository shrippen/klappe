import QtQuick
import QtQuick.Dialogs

// The app's file dialog. It is a window of its own; without a window manager nobody hands the
// keys back when it closes, and the shortcuts stay dead (Q1-19). So it activates `returnTo`
// (default: its parent window) when it closes.
FileDialog {
    property var returnTo: parentWindow

    onVisibleChanged: {
        if (!visible && returnTo) {
            returnTo.requestActivate()
        }
    }
}
