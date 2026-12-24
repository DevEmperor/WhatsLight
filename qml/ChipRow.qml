import QtQuick
import Homilia

// Day, unread divider, notices and the note about encryption, in the middle of the chat
Item {
    id: row

    required property MessageData message

    implicitHeight: chip.height + 12

    Rectangle {
        width: parent.width
        height: chip.height
        visible: row.message.kind === MessageKind.Unread
        color: Theme.surfaceHighlight
    }
    Chip {
        id: chip
        anchors.horizontalCenter: parent.horizontalCenter
        maximumWidth: Math.min(row.width * 0.82, 560)
        text: row.message.text
        iconName: row.message.kind === MessageKind.Encryption ? "lock-filled" : ""
    }
}
