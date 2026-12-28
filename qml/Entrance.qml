import QtQuick
import WhatsLight

// Lets something fade in and come the last bit of the way. Begins with restart(), or whenever "on" becomes true.
// What comes a way needs "transform: entrance.shift".
ParallelAnimation {
    id: entrance

    required property Item item
    property bool on: false
    property real fromX: 0
    property real fromY: 0
    property int time: 130
    readonly property Translate shift: Translate {}

    onOnChanged: if (on) restart()

    NumberAnimation { target: entrance.item; property: "opacity"; from: 0; to: 1; duration: Theme.time(entrance.time) }
    NumberAnimation { target: entrance.shift; property: "x"; from: entrance.fromX; to: 0; duration: Theme.time(entrance.time); easing.type: Easing.OutCubic }
    NumberAnimation { target: entrance.shift; property: "y"; from: entrance.fromY; to: 0; duration: Theme.time(entrance.time); easing.type: Easing.OutCubic }
}
