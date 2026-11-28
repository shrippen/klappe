import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The scene the shots belong to (D-49), above the tiles and the table: number and heading, the
// location (Drehort) and the synopsis, if the book has one. `scene` is the project overview's
// row, { number, heading, locationName, synopsis }, or null: then nothing shows.
//
//  14 INT. LEUCHTTURM GRAUFELD – WACHRAUM – NACHT
//  Drehort: Leuchtturm Graufeld
//  Nacht. Eine Frau sitzt am Tisch …
ColumnLayout {
    id: head

    required property var texts
    property var scene: null

    // At most this many lines of the synopsis; the rest is cut with an ellipsis.
    readonly property int synopsisLines: 3

    visible: scene !== null
    spacing: Kirigami.Units.smallSpacing / 2

    KanteHeading {
        objectName: "sceneHeading"
        Layout.fillWidth: true
        level: 4
        wrapMode: Text.WordWrap
        text: head.scene ? (head.scene.number + " " + head.scene.heading).trim() : ""
    }
    QQC2.Label {
        objectName: "sceneLocation"
        Layout.fillWidth: true
        visible: !!head.scene && !!head.scene.locationName
        elide: Text.ElideRight
        color: KanteStyle.mutedTextColor
        text: head.scene && head.scene.locationName ? head.texts.t("shot.sceneLocation", { location: head.scene.locationName }) : ""
    }
    QQC2.Label {
        objectName: "sceneSynopsis"
        Layout.fillWidth: true
        visible: !!head.scene && !!head.scene.synopsis
        wrapMode: Text.WordWrap
        maximumLineCount: head.synopsisLines
        elide: Text.ElideRight
        color: KanteStyle.textColor
        text: head.scene && head.scene.synopsis ? head.scene.synopsis : ""
    }
}
