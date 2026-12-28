import QtQuick
import WhatsLight

// Day, unread divider, notices and the note about encryption, in the middle of the chat
Item {
    id: row

    required property MessageData message
    readonly property bool encryption: message.kind === MessageKind.Encryption

    // The one above the unread messages has more room around it, so it stands out without a bar across the chat
    readonly property bool unread: message.kind === MessageKind.Unread

    implicitHeight: chip.y + chip.height + (unread ? 16 : 12)

    Chip {
        id: chip
        anchors.horizontalCenter: parent.horizontalCenter
        y: row.unread ? 8 : 0
        maximumWidth: Math.min(row.width * 0.82, 560)
        text: row.encryption ? qsTr("Messages and calls are end-to-end encrypted. Only people in this chat can read, listen to, or share them.") : row.message.text
        iconName: row.encryption ? "lock-filled" : ""
        color: row.encryption ? Theme.bubbleEncryption : Theme.bubbleSystem
        textColor: row.encryption ? Theme.contentEncryption : row.unread ? Theme.content : Theme.contentDim
        dayed: row.message.kind === MessageKind.Day
        onClicked: Ui.dayRequested(row.message.extra.at || 0, chip)
    }
}
