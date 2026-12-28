import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Switch between on and off
AbstractButton {
    id: toggle

    checkable: true
    implicitWidth: 38
    implicitHeight: 22

    contentItem: Item {}
    background: Rectangle {
        radius: height / 2
        color: toggle.checked ? Theme.accent : "transparent"
        border { width: toggle.checked ? 0 : 2; color: Theme.contentDim }
        Rectangle {
            x: toggle.checked ? parent.width - width - 3 : 5
            anchors.verticalCenter: parent.verticalCenter
            width: toggle.checked ? 16 : 12
            height: width
            radius: width / 2
            color: toggle.checked ? Theme.contentOnAccent : Theme.contentDim
            Behavior on x { NumberAnimation { duration: Theme.time(120) } }
        }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
}
