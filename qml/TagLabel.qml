import QtQuick
import WhatsLight

// A tag somebody put on a message
Rectangle {
    id: label

    property string text
    property string colour
    property int most: 140
    readonly property color ink: Theme.tag(colour)
    signal clicked()

    width: name.width + 16
    height: 19
    radius: height / 2
    // Not transparent, a wallpaper may lie behind it
    color: Qt.tint(Theme.bubbleIncoming, Qt.alpha(ink, hover.hovered ? 0.28 : 0.16))
    Accessible.role: Accessible.Button
    Accessible.name: qsTr("Tag %1").arg(text)
    Accessible.onPressAction: clicked()

    Label {
        id: name
        x: 8
        anchors.verticalCenter: parent.verticalCenter
        width: Math.min(implicitWidth, label.most)
        text: label.text
        size: 11.5
        strong: true
        color: label.ink
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: label.clicked() }
}
