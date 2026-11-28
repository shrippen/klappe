import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import Kante

// The shots as storyboard tiles (D-05): the stage has the frame of the shot's camera, below
// it the number and size on the left and the lens on the right. The stage shows the camera view
// at the start of the shot (LH-36) until the shot has a storyboard picture (LH-74), which takes
// its place; the movement is written on it, and a jump over the axis (LH-41) as a
// warning chip, not only by the tier colour. A click selects the shot. The number stands on the
// stage in a chip in the colour of the shot's camera (LH-111) with the short name beside it, and
// the camera's label is in the caption: the colour is never alone.
Item {
    id: tiles

    required property var texts
    /// The rows (`ShotRow`s with `lens_label`), already in the order to show.
    property var shots: []
    property string selectedId: ""
    // `shotImage(id, widthPx, paletteJson)` and `editRevision`: a tile's view depends on the plan
    // (an edit, undo or redo, another plan), its width and the theme, not on the selection or
    // the playhead, so only a change of those makes it again. Not `projectJson`: that is the
    // overview, it holds no plan. Without a controller the stage stays empty.
    property var controller: null
    // The element that shows an image (`show(image)`); a Rust type the tests do not have.
    property url surfaceSource: Qt.resolvedUrl("CameraSurface.qml")

    signal picked(string id)

    // The views are made one per tick (NF-05).
    readonly property int interval: viewTicker.interval
    ViewTicker {
        id: viewTicker
        controller: tiles.controller
        shown: tiles.visible
    }

    readonly property real tileMin: KanteStyle.unit(168)
    readonly property real gap: Kirigami.Units.smallSpacing
    readonly property int columns: Math.max(1, Math.floor((flow.width + gap) / (tileMin + gap)))
    readonly property real tileWidth: (flow.width - (columns - 1) * gap) / columns

    QQC2.ScrollView {
        id: scroll
        anchors.fill: parent
        contentWidth: availableWidth

        Flow {
            id: flow
            x: tiles.gap
            width: scroll.availableWidth - 2 * tiles.gap
            topPadding: tiles.gap
            bottomPadding: tiles.gap
            spacing: tiles.gap

            Repeater {
                id: items
                model: tiles.shots

                delegate: KanteTile {
                    id: tile
                    required property var modelData
                    objectName: "tile-" + modelData.id

                    width: tiles.tileWidth
                    // The tile's own height, the stage grown from its default width to this one.
                    height: implicitHeight + (width - implicitWidth) / stageAspect
                    stageAspect: modelData.aspect
                    selected: modelData.id === tiles.selectedId
                    tier: modelData.axis_jump ? KanteTile.Tier.Check : KanteTile.Tier.Good
                    name: modelData.camera_label + " · " + tiles.texts.t("size." + modelData.size)
                    figure: modelData.lens_label
                    source: modelData.image_url ? modelData.image_url : ""
                    onClicked: tiles.picked(modelData.id)

                    // The camera view over the placeholder (it paints nothing for a camera
                    // without marks), until a storyboard picture takes the stage.
                    readonly property bool wantsView: viewTicker.canPaint && tiles.visible && !modelData.image_url

                    // On screen: its rows meet the part of the list the scroll view shows.
                    readonly property real scrolled: scroll.contentItem.contentY
                    readonly property bool inView: y + height > scrolled && y < scrolled + scroll.height

                    Loader {
                        id: surface
                        objectName: "tileView-" + tile.modelData.id
                        anchors.fill: parent
                        active: tile.wantsView
                        source: tiles.surfaceSource
                        onLoaded: picture.reset()
                    }

                    ViewPicture {
                        id: picture
                        ticker: viewTicker
                        surface: surface
                        shotId: tile.modelData.id
                        wants: tile.wantsView
                        inView: tile.inView
                        width: tile.width
                    }

                    Row {
                        anchors.left: parent.left
                        anchors.top: parent.top
                        anchors.margins: Kirigami.Units.smallSpacing
                        spacing: Kirigami.Units.smallSpacing

                        KanteChip {
                            id: numberChip
                            objectName: "numberChip-" + tile.modelData.id
                            interactive: false
                            chipColor: tile.modelData.camera_color ? KanteStyle.labelColor(tile.modelData.camera_color) : KanteStyle.textColor
                            text: tile.modelData.number
                        }
                        // The name elides after the number: it gets what is left of the tile.
                        KanteChip {
                            objectName: "shortName-" + tile.modelData.id
                            visible: !!tile.modelData.short_name
                            interactive: false
                            text: tile.modelData.short_name
                            width: Math.min(implicitWidth, tile.width - 4 * Kirigami.Units.smallSpacing
                                                           - numberChip.width)
                        }
                    }

                    QQC2.Label {
                        anchors.left: parent.left
                        anchors.bottom: parent.bottom
                        anchors.margins: Kirigami.Units.smallSpacing
                        color: KanteStyle.mutedTextColor
                        font: KanteStyle.labelFont()
                        text: tiles.texts.t("movement." + tile.modelData.movement)
                    }

                    KanteChip {
                        objectName: "axisJump-" + tile.modelData.id
                        visible: tile.modelData.axis_jump
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        anchors.margins: Kirigami.Units.smallSpacing
                        interactive: false
                        chipColor: KanteStyle.warningColor
                        iconName: "dialog-warning"
                        text: tiles.texts.t("shot.axisJump")
                    }
                }
            }
        }
    }
}
