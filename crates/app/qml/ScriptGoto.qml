import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import Kante

// K-48 in the window: "Gehe zu" (Ctrl+G), a card of the search's form over the top right of the
// text with one field. "12" or "12A" is a scene, "S. 30" a page, "42 min" or "42:00" a time; what
// the session finds stands below as the place ("Szene 12 · INT. HAUS - TAG") or as the reason it
// finds none ("Keine Szene 99"). Enter goes there and closes the card, Esc closes it without.
// The session reads the input and finds the place; the card only asks and shows.
//
//  +-------------------------------------------------+
//  | [ 42 min                                      ] x |
//  | Minute 42 · Szene 38                             |
//  +-------------------------------------------------+
HitCard {
    id: bar

    required property var texts
    required property var controller
    /// Sends what was typed to the session before it is asked.
    required property var flush
    /// Puts the cursor at a place: `{ line, page, … }` of `scriptGoto`.
    required property var goTo
    /// The answer for the input: `{ found, text, line, page }` (`scriptGoto`).
    property var aim: ({ found: false, text: "", line: 0, page: 0 })
    readonly property alias field: field
    /// The card closed: the text takes the keys again.
    signal closed()

    previousText: ""
    nextText: ""
    previousName: "previousGoto"
    nextName: "nextGoto"
    closeText: texts.t("goto.close")
    closeName: "closeGoto"
    stepping: false
    escapeCloses: true
    onCloseRequested: close()

    function open() {
        flush()
        visible = true
        field.text = ""
        read()
        field.forceActiveFocus()
    }

    function close() {
        if (!visible) {
            return
        }
        visible = false
        closed()
    }

    function read() {
        aim = JSON.parse(controller.scriptGoto(field.text))
    }

    /// Goes to the place the input names and closes; a place it does not find keeps the card
    /// open, the reason below.
    function jump() {
        read()
        if (!aim.found) {
            return
        }
        const place = aim
        close()
        goTo(place)
    }

    lead: [
        KanteTextField {
            id: field
            objectName: "gotoField"
            Layout.fillWidth: true
            placeholderText: bar.texts.t("goto.hint")
            Accessible.name: bar.texts.t("goto.find")
            onTextEdited: bar.read()
            Keys.onReturnPressed: bar.jump()
            Keys.onEnterPressed: bar.jump()
            Keys.onEscapePressed: bar.close()
        }
    ]

    QQC2.Label {
        objectName: "gotoAim"
        Layout.fillWidth: true
        visible: text !== ""
        wrapMode: Text.Wrap
        font.bold: bar.aim.found
        color: bar.aim.found ? KanteStyle.textColor : KanteStyle.mutedTextColor
        text: bar.aim.text
    }
}
