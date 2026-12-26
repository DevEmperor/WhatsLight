import QtQuick
import WhatsLight

// A camera or shared screen of the call with round corners
Rounded {
    property alias slot: video.slot
    property alias mirrored: video.mirrored
    property alias fill: video.fill
    readonly property bool active: video.active

    radius: 14
    CallVideo { id: video; anchors.fill: parent }
}
