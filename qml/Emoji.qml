import QtQuick
import WhatsLight

// An emoji that grows under the pointer. It is drawn once in its largest size and shown smaller until then, so it stays
// sharp and grows without jumps.
Item {
    id: emoji

    property string text
    property real size: 23
    property real largest: 1.25
    property bool grown: false

    width: size
    height: size

    Text {
        anchors.centerIn: parent
        text: emoji.text
        color: "black"
        font.pointSize: Theme.points(emoji.size * emoji.largest)
        renderType: Text.NativeRendering
        layer { enabled: true; smooth: true; mipmap: true }
        scale: emoji.grown ? 1 : 1 / emoji.largest
        Behavior on scale { NumberAnimation { duration: 160; easing { type: Easing.OutBack; overshoot: 1.2 } } }
    }
}
