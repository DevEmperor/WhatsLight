import QtQuick
import WhatsLight

// How many votes an answer has, next to the one with the most
Rectangle {
    id: bar

    property real share: 0
    property bool wrong: false

    height: 8
    radius: 4
    color: Theme.divider

    Rectangle {
        width: Math.min(parent.width, bar.share > 0 ? Math.max(height, parent.width * bar.share) : 0)
        height: parent.height
        radius: parent.radius
        color: bar.wrong ? Theme.negative : Theme.accent
        Behavior on width { NumberAnimation { duration: Theme.time(200); easing.type: Easing.OutCubic } }
    }
}
