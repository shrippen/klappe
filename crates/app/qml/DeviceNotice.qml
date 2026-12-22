import QtQuick
import Kante

// Over the module: this machine's device id was unusable and has been made anew. The note stays
// until the user closes it; on the status line the next message would replace it, or it an error.
KanteCallout {
    id: notice

    property var controller

    visible: controller.deviceNotice !== ""
    kind: KanteCallout.Kind.Info
    dismissible: true
    // The binding on `visible` decides; hiding by hand would cut it for a later note.
    autoHide: false
    text: controller.deviceNotice
    onDismissed: controller.deviceNotice = ""
}
