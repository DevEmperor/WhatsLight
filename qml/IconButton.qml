import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Round button with only an icon. The hint appears after a moment.
AbstractButton {
    id: button

    property string iconName
    property int iconSize: 24
    property color tint: Theme.content
    property color fill: "transparent"
    property string hint

    implicitWidth: 40
    implicitHeight: 40
    // Not dim while a menu above disables everything
    opacity: enabled || parent && !parent.enabled ? 1 : 0.4
    Accessible.name: hint

    background: Rectangle {
        radius: Math.min(width, height) / 2
        color: button.fill
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: button.down ? Theme.surfacePressed : Theme.surfaceHighlight
            visible: button.down || button.hovered || button.visualFocus
        }
    }
    contentItem: Item {
        Icon {
            anchors.centerIn: parent
            iconName: button.iconName
            size: button.iconSize
            color: button.tint
        }
    }

    HoverHandler { cursorShape: Qt.PointingHandCursor }
    Hint { text: button.hint; shown: button.hovered && !button.down }
}
