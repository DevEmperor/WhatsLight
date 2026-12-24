import QtQuick

Rectangle {
    id: chip

    property alias text: label.text
    property real maximumWidth: 500

    width: Math.min(maximumWidth, label.implicitWidth + 24)
    height: label.height + 8
    radius: Theme.bubbleRadius
    color: Theme.bubbleSystem

    Rectangle {
        z: -1
        y: 1
        width: parent.width
        height: parent.height
        radius: parent.radius
        color: Theme.bubbleShadow
    }
    Text {
        id: label
        x: 12
        y: 4
        width: Math.min(implicitWidth, chip.maximumWidth - 24)
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        horizontalAlignment: Text.AlignHCenter
        lineHeightMode: Text.FixedHeight
        lineHeight: 19
        color: Theme.contentDim
        font.pointSize: Theme.smallSize
        renderType: Text.NativeRendering
    }
}
