import QtQuick
import WhatsLight

// A personal invitation to a group
Bubble {
    id: row

    readonly property var invite: message.extra

    paddingTop: 8
    paddingBottom: 0
    paddingLeft: 0
    paddingRight: 0
    metaBottom: 45
    contentWidth: Math.min(maximumContentWidth, 320)
    contentHeight: column.implicitHeight + 64

    Column {
        id: column
        x: 12
        width: parent.width - 24
        spacing: 9
        Item {
            width: parent.width
            height: 46
            Avatar { size: 46; person: row.invite.jid || ""; group: true }
            Column {
                x: 58
                width: parent.width - x
                anchors.verticalCenter: parent.verticalCenter
                spacing: 2
                Label { width: parent.width; text: row.invite.name || qsTr("Group"); size: 15.5; strong: true }
                Label { width: parent.width; text: qsTr("WhatsApp group invite"); size: 13; dim: true }
            }
        }
        Label { width: parent.width; visible: text; text: row.invite.text || ""; size: 14; wrapMode: Text.Wrap; maximumLineCount: 6 }
    }
    CardActions {
        y: parent.height - 39
        width: parent.width
        entries: [{
            text: row.invite.member ? qsTr("Open chat") : row.invite.expired ? qsTr("Invitation expired") : row.message.outgoing ? qsTr("Invitation sent") : qsTr("Join group"),
            off: !row.invite.member && (row.invite.expired || row.message.outgoing),
            run: () => row.invite.member ? Ui.openChat(row.invite.jid)
                : Ui.dialog("acceptInvite", { chat: row.invite.jid, code: row.invite.code, expires: row.invite.expires, admin: row.invite.admin, title: row.invite.name })
        }]
    }
}
