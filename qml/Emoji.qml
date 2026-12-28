import QtQuick
import WhatsLight

// An emoji that grows under the pointer. The font draws it in its own size before and afterwards, which is the only way
// to get clean edges. In between, a picture of the large one grows, as a font would jump from size to size.
Item {
    id: emoji

    property string text
    property real size: 23
    property real largest: 1.25
    property bool grown: false
    readonly property bool moving: growth.running

    width: size
    height: size

    Text {
        anchors.centerIn: parent
        visible: !large.visible
        text: emoji.text
        color: "black"
        font.pointSize: Theme.points(emoji.size)
        renderType: Text.NativeRendering
    }
    Text {
        id: large
        anchors.centerIn: parent
        visible: emoji.grown || emoji.moving
        // Some are a little wider than the font says, and the picture ends where the text ends
        padding: 4
        text: emoji.text
        color: "black"
        font.pointSize: Theme.points(emoji.size * emoji.largest)
        renderType: Text.NativeRendering
        layer { enabled: emoji.moving; smooth: true; mipmap: true }
        scale: emoji.grown ? 1 : 1 / emoji.largest
        Behavior on scale { NumberAnimation { id: growth; duration: Theme.time(160); easing { type: Easing.OutBack; overshoot: 1.2 } } }
    }
}
