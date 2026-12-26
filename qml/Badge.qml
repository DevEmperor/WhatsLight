import QtQuick
import WhatsLight

// How many are unread, in a circle that grows with the number
Rectangle {
    id: badge

    property string text
    property real size: 20
    property alias textSize: number.size
    property alias ink: number.color

    width: Math.max(height, number.implicitWidth + 12)
    height: size
    radius: height / 2
    color: Theme.accent

    CentredLabel { id: number; text: badge.text; size: 12; strong: true; color: Theme.contentOnAccent }
}
