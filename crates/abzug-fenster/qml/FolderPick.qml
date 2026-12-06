import QtQuick
import QtQuick.Dialogs

// Qt's folder dialog; `chosen` carries the folder as the `file://` URL text.
FolderDialog {
    signal chosen(string url)

    onAccepted: chosen(selectedFolder.toString())
}
