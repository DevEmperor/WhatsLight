import QtQuick
import WhatsLight

// A channel found through its link
Dialog {
    id: dialog

    property var given: ({}) // {id, name, text, followers, verified, role, link}
    readonly property bool followed: !!given.role && given.role !== "guest"

    confirm: followed ? qsTr("Open channel") : qsTr("Follow")
    onConfirmed: followed ? Ui.openChat(given.id) : Core.send({ do: "follow_channel", id: given.id })

    Avatar { anchors.horizontalCenter: parent.horizontalCenter; size: 96; person: dialog.given.id || ""; symbol: "channels-filled" }
    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        topPadding: 6
        spacing: 6
        Label { width: Math.min(implicitWidth, dialog.width - 90); text: dialog.given.name || ""; size: 20 }
        Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!dialog.given.verified; iconName: "verified"; size: 18; color: Theme.accent }
    }
    Label { anchors.horizontalCenter: parent.horizontalCenter; text: dialog.given.count === "1" ? qsTr("Channel · 1 follower") : qsTr("Channel · %1 followers").arg(dialog.given.count || 0); size: 14; dim: true }
    Label { width: parent.width; topPadding: 8; visible: text !== ""; text: dialog.given.text || ""; size: 14.5; wrapMode: Text.Wrap; maximumLineCount: 8 }
}
