import QtQuick
import WhatsLight

// Lies on the edge of a row that scrolls sideways. What does not fit fades out there instead of being cut through.
Rectangle {
    id: fade

    required property Flickable row
    property bool atStart: false
    property color ground: Theme.surface

    anchors { top: row.top; bottom: row.bottom }
    x: atStart ? row.x : row.x + row.width - width
    width: 36
    visible: row.visible && opacity > 0
    opacity: (atStart ? row.contentX : row.contentWidth - row.width - row.contentX) > 20 ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: Theme.time(120) } }
    gradient: Gradient {
        orientation: Gradient.Horizontal
        GradientStop { position: 0; color: fade.atStart ? fade.ground : Qt.alpha(fade.ground, 0) }
        GradientStop { position: 1; color: fade.atStart ? Qt.alpha(fade.ground, 0) : fade.ground }
    }
}
