import QtQuick
import WhatsLight

// A call in the chat, a click calls again
Bubble {
    id: row

    readonly property var call: message.extra

    paddingTop: 3
    paddingRight: 3
    paddingBottom: 3
    paddingLeft: 3
    metaBottom: 9
    metaRight: 12
    boxCorner: true
    contentWidth: Math.min(maximumContentWidth, 250)
    contentHeight: 58

    Rectangle {
        anchors.fill: parent
        radius: 6
        color: Theme.bubbleOverlay
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Call again")
        Accessible.onPressAction: again()
        function again() { Ui.dialog("callAgain", { chat: Ui.chat.id, title: Ui.chat.title, group: !!Ui.chat.group, video: !!row.call.video }) }

        Rectangle {
            x: 8
            anchors.verticalCenter: parent.verticalCenter
            width: 40
            height: 40
            radius: 20
            color: Theme.bubbleOverlay
            Icon {
                anchors.centerIn: parent
                iconName: row.call.video ? "video-filled" : row.call.missed ? "call-missed" : "call-filled"
                size: 22
                color: row.call.missed ? Theme.negative : Theme.contentDim
            }
        }
        Column {
            x: 60
            width: parent.width - x - 8
            anchors.verticalCenter: parent.verticalCenter
            Label { width: parent.width; text: row.call.title || ""; size: 14.2 }
            Label { width: parent.width - 50; text: row.call.text || ""; size: 13; dim: true }
        }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: parent.again() }
    }
}
