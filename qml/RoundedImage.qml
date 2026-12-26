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
    readonly property bool ready: image.status === Image.Ready

    readonly property size pixels: Qt.size(Math.round(width * Screen.devicePixelRatio), Math.round(height * Screen.devicePixelRatio))
    readonly property int pixelRadius: Math.round(radius * Screen.devicePixelRatio)

    Rectangle {
        anchors.fill: parent
        radius: root.radius
        color: Theme.bubbleOverlay
        visible: !root.ready
    }
    Image {
        anchors.fill: parent
        visible: !root.ready
        source: root.ready ? "" : Pictures.preview(root.preview, root.pixelRadius)
        sourceSize: root.pixels
        asynchronous: true
    }
    Image {
        id: image
        anchors.fill: parent
        source: root.film ? Pictures.still(root.path, root.pixelRadius) : Pictures.file(root.path, root.pixelRadius)
        sourceSize: root.pixels
        asynchronous: true
    }
    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 28
        bottomLeftRadius: root.radius
        bottomRightRadius: root.radius
        visible: root.shade
        gradient: Gradient {
            GradientStop { position: 0; color: "transparent" }
            GradientStop { position: 1; color: Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.5) }
        }
    }
}
