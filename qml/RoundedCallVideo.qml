import QtQuick
import QtQuick.Effects
import WhatsLight

// A camera or shared screen of the call with round corners
Item {
    id: root

    property alias slot: video.slot
    property alias mirrored: video.mirrored
    property alias fill: video.fill
    property int radius: 14
    readonly property bool active: video.active

    CallVideo {
        id: video
        anchors.fill: parent
        visible: root.visible
        layer.enabled: true
        layer.effect: MultiEffect { maskEnabled: true; maskSource: mask; maskThresholdMin: 0.5; maskSpreadAtMin: 1 }
    }
    Rectangle { id: mask; anchors.fill: parent; radius: root.radius; visible: false; layer.enabled: true }
}
