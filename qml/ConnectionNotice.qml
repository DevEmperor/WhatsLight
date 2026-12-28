import QtQuick
import WhatsLight

// Above the list while messages are loaded, the connection is gone or WhatsApp has restricted the account
Rectangle {
    id: notice

    readonly property var link: Core.state.link || ({})
    readonly property bool connected: link.state === "connected"
    readonly property bool syncing: !!link.syncing && connected
    // Set as long as WhatsApp keeps us from writing to new people
    readonly property string until: Ui.more.limits && Ui.more.limits.locked_until_time || ""
    readonly property bool restricted: connected && !syncing && until !== ""
    // Set once WhatsApp has said when it stops accepting this version
    readonly property string expires: Ui.more.limits && Ui.more.limits.expires_time || ""
    readonly property bool outdated: connected && !syncing && !restricted && expires !== ""
    // Until then WhatsApp decides, connecting again does not help
    readonly property bool refused: link.state === "failed"
    readonly property bool wanted: !!link.linked && (syncing || restricted || outdated || !connected && link.state !== "starting")

    visible: wanted
    implicitHeight: Math.max(64, words.implicitHeight + 24)
    radius: 12
    color: syncing ? Theme.accentDim : Theme.surfaceEmphasized

    Icon {
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        visible: !notice.syncing
        iconName: notice.restricted || notice.outdated || notice.refused ? "error" : "cloud-off"
        color: Theme.contentDim
    }
    Lazy {
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        wanted: notice.syncing
        sourceComponent: Ring { size: 24; thickness: 2.6; percent: notice.link.percent || -1; color: Theme.accentEmphasized }
    }
    Column {
        id: words
        x: 54
        width: parent.width - x - (retry.visible ? retry.width + 12 : 16)
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label {
            width: parent.width
            text: notice.syncing ? qsTr("Loading your messages") : notice.restricted ? qsTr("Your account is restricted")
                  : notice.outdated ? qsTr("WhatsLight needs an update soon") : notice.link.state === "connecting" ? qsTr("Connecting") : qsTr("Not connected")
            size: 14.5
            strong: true
        }
        Paragraph {
            width: parent.width
            text: notice.syncing ? qsTr("%1 % done, keep your phone online").arg(notice.link.percent || 0)
                  : notice.restricted ? qsTr("WhatsApp lets you write only to people you already have a chat with until %1").arg(notice.until)
                  : notice.outdated ? qsTr("WhatsApp accepts this version until %1").arg(notice.expires)
                  : notice.link.state === "connecting" ? qsTr("This takes a moment") : notice.link.reason || qsTr("Check your internet connection")
            size: 13
            dim: true
        }
    }
    PushButton {
        id: retry
        visible: !notice.connected && notice.link.state !== "connecting"
        anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
        flat: true
        text: qsTr("Reconnect")
        onClicked: Core.send({ do: "reconnect" })
    }
}
