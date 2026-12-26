import QtQuick

// How far something is, from 0 to 1. A light runs along it as long as nobody knows.
Item {
    id: line

    property real progress: -1
    property color color: Theme.accent
    property color ground: Theme.dark ? Qt.rgba(1, 1, 1, 0.15) : Qt.rgba(0, 0, 0, 0.12)

    implicitHeight: 4

    Rectangle { anchors.fill: parent; radius: height / 2; color: line.ground }
    Rectangle {
        height: parent.height
        width: Math.max(height, parent.width * Math.min(1, line.progress))
        radius: height / 2
        color: line.color
        visible: line.progress > 0
    }
    Rectangle {
        id: light
        // From one end to the other, short where it turns up and goes
        property real at: 0
        readonly property real head: Math.min(1, at * 1.35)
        readonly property real tail: Math.max(0, at * 1.35 - 0.35)
        x: parent.width * tail
        width: Math.max(height, parent.width * (head - tail))
        height: parent.height
        radius: height / 2
        color: line.color
        visible: line.progress < 0
        NumberAnimation on at { running: light.visible; from: 0; to: 1; duration: 1300; loops: Animation.Infinite; easing.type: Easing.InOutSine }
    }
}
