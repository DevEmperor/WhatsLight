import QtQuick
import QtQuick.Effects

// Cuts whatever is inside at round corners. That takes a picture of its own on the graphics card, so it is only for
// videos and cameras. Pictures get their corners in Pictures, plain surfaces have a radius
Item {
    id: root

    property real radius: 0
    default property alias content: inside.data

    Item {
        id: inside
        anchors.fill: parent
        layer.enabled: root.visible && root.radius > 0
        layer.effect: MultiEffect { maskEnabled: true; maskSource: mask; maskThresholdMin: 0.5; maskSpreadAtMin: 1 }
    }
    Rectangle { id: mask; anchors.fill: parent; radius: root.radius; visible: false; layer.enabled: inside.layer.enabled }
}
