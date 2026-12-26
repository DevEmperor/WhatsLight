import QtQuick
import WhatsLight

Rectangle {
    id: chip

    property alias text: label.text
    property string iconName
    property real maximumWidth: 500
    property color textColor: Theme.contentDim

    width: Math.min(maximumWidth, label.implicitWidth + 24 + (iconName ? 18 : 0))
    height: label.height + 8
    radius: Theme.bubbleRadius
    color: Theme.bubbleSystem
    Accessible.role: Accessible.StaticText
    Accessible.name: text

    Rectangle {
        z: -1
        y: 1
        width: parent.width
        height: parent.height
        radius: parent.radius
        color: Theme.bubbleShadow
    }
    Icon { x: 10; y: 7; visible: chip.iconName; iconName: chip.iconName; size: 14; color: chip.textColor }
    Text {
        id: label
        x: chip.iconName ? 28 : 12
        y: 4
        width: Math.min(implicitWidth, chip.maximumWidth - x - 12)
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        horizontalAlignment: Text.AlignHCenter
        lineHeightMode: Text.FixedHeight
        lineHeight: 19
        color: chip.textColor
        font.pointSize: Theme.smallSize
        renderType: Text.NativeRendering
    }
}
