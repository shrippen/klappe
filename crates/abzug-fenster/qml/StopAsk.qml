import QtQuick
import Kante

// Closing the window during a run: asked here, in the page, not in a dialog of the system.
KanteCallout {
    id: ask

    required property var texts
    signal stop()
    signal keep()

    kind: KanteCallout.Kind.Warn
    title: ask.texts.t("stop.title")
    text: ask.texts.t("stop.text")

    KanteButton {
        objectName: "stopQuit"
        text: ask.texts.t("stop.quit")
        emphasis: KanteButton.Emphasis.Destructive
        onClicked: ask.stop()
    }
    KanteButton {
        objectName: "stopKeep"
        text: ask.texts.t("stop.keep")
        onClicked: ask.keep()
    }
}
