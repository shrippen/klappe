import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The project's own words (K-24), a tab of the project dialog: one list each for times of
// day, heading prefixes, extensions, transitions and story days. The built-in words are
// always there and are not listed.
//
//   TAGESZEITEN
//   [DÄMMERUNG · Nacht ×] [VORABEND · Tag ×]
//   [ Wort eingeben, Enter fügt hinzu          ] [Tag ▾]
ColumnLayout {
    id: form

    required property var texts
    required property var controller
    /// `Overview.words`: `{ prefixes, extensions, transitions, story_days, times }`, an empty
    /// list left out.
    required property var words

    readonly property var lists: ["times", "prefixes", "extensions", "transitions", "story_days"]

    spacing: Kirigami.Units.largeSpacing

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        text: form.texts.t("words.hint")
    }

    Repeater {
        model: form.lists

        WordListField {
            required property string modelData
            objectName: "words_" + modelData
            Layout.fillWidth: true
            texts: form.texts
            controller: form.controller
            list: modelData
            entries: modelData === "times"
                ? (form.words.times || [])
                : (form.words[modelData] || []).map(word => ({ word: word }))
        }
    }
}
