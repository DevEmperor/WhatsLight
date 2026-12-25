import QtQuick
import QtQuick.Effects
import WhatsLight

// Ground of menus and dialogs with a soft shadow
Item {
    property real radius: 16
    property color color: Theme.surfaceElevated

    RectangularShadow {
        anchors.fill: parent
        offset.y: 4
        radius: parent.radius
        blur: 22
        color: Theme.shadow
    }
    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: parent.color
        border { width: Theme.dark ? 1 : 0; color: Theme.divider }
    }
}
