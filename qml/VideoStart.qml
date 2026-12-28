import QtQuick
import WhatsLight

// Stands in for a video until its player has a picture. That one waits for the pictures after the first, and a photo with
// music, as many put into their status, has the second one only after many seconds.
Image {
    id: start

    required property string path
    required property var output
    readonly property bool needed: output.sourceRect.width <= 0
    property bool due: false

    anchors.fill: output
    visible: needed
    source: path && needed && due ? Pictures.still(path, 0, 1920) : ""
    // The numbers are the same
    fillMode: output.fillMode
    asynchronous: true
    cache: false
    // Nearly always the player is faster
    Timer { interval: 250; running: start.needed; onTriggered: start.due = true }
}
