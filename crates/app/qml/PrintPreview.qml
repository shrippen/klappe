import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// D-81: one page of the print as `previewScript` laid it out, whole, with the page turner
// under it (‹ Seite 3 von 98 ›; keys: arrows, Page Up/Down, Home, End). Only the page shown
// is handed to the window.
FocusScope {
    id: preview

    enum From {
        Shown,
        Start
    }

    required property var controller
    required property var texts
    property int pages: 0
    /// From 0.
    property int page: 0
    /// The pages shown are those before: what is chosen now cannot be printed.
    property bool stale: false
    readonly property real staleOpacity: 0.4
    readonly property var noSheet: ({ fontPt: 0, ascentPt: 0, pages: [] })

    activeFocusOnTab: true
    Accessible.role: Accessible.Graphic
    Accessible.name: texts.t("script.preview")

    /// Drops the pages: they may be another project's.
    function clear() {
        pages = 0
        page = 0
        stale = false
        view.sheet = noSheet
    }

    /// Lays `request` out; returns why it cannot be printed, else "".
    function refresh(request, from) {
        const shown = from === PrintPreview.From.Shown && pages > 0 ? page : -1
        const result = JSON.parse(controller.previewScript(request, shown))
        stale = result.error !== ""
        if (stale) {
            return result.error
        }
        pages = result.pages
        page = result.page
        show()
        return ""
    }

    function show() {
        view.sheet = pages > 0 ? JSON.parse(controller.previewPage(page)) : noSheet
    }

    function goTo(index) {
        const next = Math.max(0, Math.min(index, pages - 1))
        if (next === page) {
            return
        }
        page = next
        show()
    }

    Keys.onPressed: event => {
        const targets = {
            [Qt.Key_Left]: page - 1, [Qt.Key_PageUp]: page - 1,
            [Qt.Key_Right]: page + 1, [Qt.Key_PageDown]: page + 1,
            [Qt.Key_Home]: 0, [Qt.Key_End]: pages - 1
        }
        if (targets[event.key] === undefined) {
            return
        }
        goTo(targets[event.key])
        event.accepted = true
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: Kirigami.Units.smallSpacing

        PrintView {
            id: view
            objectName: "sheet"
            Layout.fillWidth: true
            Layout.fillHeight: true
            controller: preview.controller
            texts: preview.texts
            fit: PrintView.Fit.Page
            interactive: false
            opacity: preview.stale ? preview.staleOpacity : 1

            TapHandler { onTapped: preview.forceActiveFocus() }
        }
        RowLayout {
            Layout.alignment: Qt.AlignHCenter

            KanteToolButton {
                objectName: "previous"
                text: "‹"
                Accessible.name: preview.texts.t("script.previousPage")
                enabled: preview.page > 0
                onClicked: preview.goTo(preview.page - 1)
            }
            KanteSectionLabel {
                objectName: "pageNumber"
                text: preview.pages > 0 ? preview.texts.t("script.pageOf", { page: preview.page + 1, pages: preview.pages }) : ""
            }
            KanteToolButton {
                objectName: "next"
                text: "›"
                Accessible.name: preview.texts.t("script.nextPage")
                enabled: preview.page < preview.pages - 1
                onClicked: preview.goTo(preview.page + 1)
            }
        }
    }

    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.color: KanteStyle.focusColor
        visible: preview.activeFocus
    }
}
