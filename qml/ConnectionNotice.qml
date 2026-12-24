import QtQuick
import Homilia

// Above the list while messages are loaded or the connection is gone
Rectangle {
    id: notice

    readonly property var link: Core.state.link
    readonly property bool syncing: !!link && link.syncing && link.state === "connected"

    width: parent ? parent.width - 40 : 0
    x: 20
    height: 64
    radius: 12
    color: syncing ? Theme.accentDim : Theme.surfaceEmphasized

    Icon {
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        iconName: notice.syncing ? "refresh" : "cloud-off"
        color: notice.syncing ? Theme.accentEmphasized : Theme.contentDim
        RotationAnimation on rotation { running: notice.syncing || (notice.link && notice.link.state === "connecting"); from: 0; to: notice.syncing ? 360 : 0; duration: 1400; loops: Animation.Infinite }
    }
    Column {
        x: 54
        width: parent.width - x - (retry.visible ? retry.width + 12 : 16)
        anchors.verticalCenter: parent.verticalCenter
        Label {
            width: parent.width
            text: notice.syncing ? qsTr("Loading your messages") : notice.link && notice.link.state === "connecting" ? qsTr("Connecting") : qsTr("Not connected")
            size: 14.5
            strong: true
        }
        Label {
            width: parent.width
            text: notice.syncing ? qsTr("%1 % done, keep your phone online").arg(notice.link.percent || 0)
                                 : notice.link && notice.link.state === "connecting" ? qsTr("This takes a moment")
                                 : (notice.link && notice.link.reason) || qsTr("Check your internet connection")
            size: 13
            dim: true
        }
    }
    PushButton {
        id: retry
        visible: !notice.syncing && !!notice.link && notice.link.state !== "connecting"
        anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
        flat: true
        text: qsTr("Reconnect")
        onClicked: Core.send({ do: "reconnect" })
    }
}
