import QtQuick
import WhatsLight

// Day, unread divider, notices and the note about encryption, in the middle of the chat
Item {
    id: row

    required property MessageData message
    readonly property bool encryption: message.kind === MessageKind.Encryption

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
        text: row.encryption ? qsTr("Messages and calls are end-to-end encrypted. Only people in this chat can read, listen to, or share them.") : row.message.text
        iconName: row.encryption ? "lock-filled" : ""
        color: row.encryption ? Theme.bubbleEncryption : Theme.bubbleSystem
        textColor: row.encryption ? Theme.contentEncryption : Theme.contentDim
    }
}
