pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante

// The paper of a PDF of the screenplay or the treatment.
ColumnLayout {
    id: choice

    required property var texts
    /// `{ id, label }` each.
    property var papers: []
    /// The chosen id.
    property string paper: "a4"
    signal picked(string paper)

    spacing: Kirigami.Units.smallSpacing

    KanteSectionLabel { text: choice.texts.t("script.paper") }
    KanteSegmented {
        objectName: "paper"
        Accessible.name: choice.texts.t("script.paper")
        model: choice.papers.map(p => p.label)
        currentIndex: choice.papers.findIndex(p => p.id === choice.paper)
        onActivated: index => {
            choice.picked(choice.papers[index].id)
            // The segment control assigns its index and so drops the binding.
            currentIndex = Qt.binding(() => choice.papers.findIndex(p => p.id === choice.paper))
        }
    }
}
