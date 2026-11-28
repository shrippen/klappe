import QtQuick

// Q3-01: the plan fits itself when it opens (a project, another scene's plan: `openKey` changes)
// once it has a size and content, and on request (the canvas' own `fit`). A later change of the
// canvas' size, e.g. a new track in the timeline, keeps the scale and the model point in the
// middle of the view. The window's layout settles within the first moments after a plan opens
// (the timeline gets its height): until then a resize still fits.
Item {
    id: fit

    /// The canvas (KanteShapeCanvas), the view with `fitOnLoad` off.
    required property var view
    /// There is a plan to fit.
    property bool planOpen: false
    /// Changes when another plan opens.
    property string openKey: ""

    readonly property int settleMs: 200

    property bool _pending: true
    property bool _settling: false
    // The fit or the shift is ours; any other change of zoom or pan is the user's.
    property bool _own: false
    property real _width: 0
    property real _height: 0

    onOpenKeyChanged: {
        _pending = true
        Qt.callLater(_fitOpen)
    }
    onPlanOpenChanged: {
        if (_pending) {
            Qt.callLater(_fitOpen)
        }
    }

    Component.onCompleted: {
        _width = view.width
        _height = view.height
        _fitOpen()
    }

    function _fitOpen() {
        if (!_pending || !planOpen || view.width <= 0 || view.height <= 0) {
            return
        }

        _pending = false
        _settling = true
        settle.restart()
        _own = true
        view.fit()
        _own = false
    }

    function _byHand() {
        if (!_own) {
            _settling = false
        }
    }

    Timer {
        id: settle
        interval: fit.settleMs
        onTriggered: fit._settling = false
    }

    Connections {
        target: fit.view

        function onWidthChanged() {
            fit._own = true
            if (fit._settling) {
                fit.view.fit()
            } else if (!fit._pending && fit._width > 0) {
                fit.view.panX += (fit.view.width - fit._width) / 2
            }
            fit._own = false
            fit._width = fit.view.width
            fit._fitOpen()
        }

        function onHeightChanged() {
            fit._own = true
            if (fit._settling) {
                fit.view.fit()
            } else if (!fit._pending && fit._height > 0) {
                fit.view.panY += (fit.view.height - fit._height) / 2
            }
            fit._own = false
            fit._height = fit.view.height
            fit._fitOpen()
        }

        // A zoom or a drag by hand ends the settling: the next resize keeps the view.
        function onZoomChanged() { fit._byHand() }
        function onPanXChanged() { fit._byHand() }
        function onPanYChanged() { fit._byHand() }

        // A new plan's size arrives with its content.
        function onContentWidthChanged() {
            if (fit._pending) {
                Qt.callLater(fit._fitOpen)
            }
        }
    }
}
