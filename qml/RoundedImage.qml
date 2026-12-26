import QtQuick
import WhatsLight

// Picture of a message with round corners: first the small preview that came with it, then the file
Item {
    id: root

    property string path
    property bool film: false // the file is a video
    property string preview
    property int radius: 6
    property bool shade: false // behind a white time
    property bool dimmed: false // darker, for a number on it. Something dark in front would leave a bright edge
    readonly property bool ready: image.status === Image.Ready

    readonly property size pixels: Qt.size(Math.round(width * Screen.devicePixelRatio), Math.round(height * Screen.devicePixelRatio))
    readonly property int pixelRadius: Math.round(radius * Screen.devicePixelRatio)

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: root.dimmed ? "black" : Theme.bubbleOverlay
        visible: !root.ready || root.dimmed
    }
    Image {
        anchors.fill: parent
        visible: !root.ready
        opacity: image.opacity
        source: root.ready ? "" : Pictures.preview(root.preview, root.pixelRadius)
        sourceSize: root.pixels
        asynchronous: true
    }
    Image {
        id: image
        anchors.fill: parent
        opacity: root.dimmed ? 0.55 : 1
        source: root.film ? Pictures.still(root.path, root.pixelRadius) : Pictures.file(root.path, root.pixelRadius)
        sourceSize: root.pixels
        asynchronous: true
    }
    Shade { radius: root.radius; visible: root.shade }
}
