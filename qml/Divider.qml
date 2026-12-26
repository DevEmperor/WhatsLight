import QtQuick
import WhatsLight

// A thin line that parts two things. It gets a width or a height, the other side is one pixel of the screen everywhere.
// With a scale like 125 % a line of height 1 would be one pixel here and two pixels there.
Rectangle {
    readonly property real thin: Math.max(1, Math.floor(Screen.devicePixelRatio)) / Screen.devicePixelRatio
    implicitWidth: thin
    implicitHeight: thin
    color: Theme.divider
}
