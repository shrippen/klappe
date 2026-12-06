import QtQuick
import org.kde.kirigami as Kirigami
import Kante
import io.github.shrippen.abzug

// D-70: the Abzug window. One page (AbzugPage); the controller does the work in Rust.
Kirigami.ApplicationWindow {
    id: root

    title: tx.t("app.name")
    width: Kirigami.Units.gridUnit * 40
    height: Kirigami.Units.gridUnit * 44
    minimumWidth: Kirigami.Units.gridUnit * 28
    minimumHeight: Kirigami.Units.gridUnit * 30
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None
    color: KanteStyle.backgroundColor

    // How often cards and the free space of the targets are looked at again.
    readonly property int refreshMs: 3000

    Controller { id: ctl }
    Texts { id: tx; source: ctl.texts }

    Binding { target: KanteStyle; property: "kind"; value: KanteStyle.Kind.Kante }
    KanteScope { target: root.contentItem }

    Timer {
        interval: root.refreshMs
        repeat: true
        running: true
        onTriggered: ctl.refresh()
    }

    // A run in progress is not closed away unasked: the page asks first.
    onClosing: close => {
        if (ctl.state === "running") {
            close.accepted = false
            page.askStop = true
        }
    }

    pageStack.initialPage: Kirigami.Page {
        padding: 0
        background: Rectangle { color: KanteStyle.backgroundColor }

        AbzugPage {
            id: page
            anchors.fill: parent
            controller: ctl
            texts: tx
            onQuitNow: Qt.exit(1)
        }
    }
}
