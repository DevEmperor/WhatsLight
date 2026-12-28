import QtQuick
import WhatsLight

Rectangle {
    id: header

    readonly property var chat: Ui.chat || ({})
    readonly property bool callable: !!chat.id && !chat.channel && !chat.me && !chat.bot && !chat.closed

    height: Theme.headerHeight
    color: Theme.surface

    // Another chat is shown
    function enter() { entrance.restart() }
    Entrance { id: entrance; item: whose; time: 140 }

    Item {
        id: whose
        anchors { left: parent.left; right: buttons.left; top: parent.top; bottom: parent.bottom }
        Avatar {
            id: avatar
            x: 16
            anchors.verticalCenter: parent.verticalCenter
            size: 40
            person: header.chat.id || ""
            group: !!header.chat.group
            symbol: header.chat.channel ? "channels" : group ? "group-filled" : "person-filled"
        }
        Column {
            anchors { left: avatar.right; leftMargin: 15; right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
            spacing: 2
            Row {
                width: parent.width
                spacing: 5
                Label { width: Math.min(implicitWidth, parent.width - 24); text: header.chat.title || ""; size: 16; strong: true }
                Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!header.chat.verified; iconName: "verified"; size: 16; color: Theme.accent }
            }
            Label {
                width: parent.width
                visible: text
                text: header.chat.subtitle || ""
                size: 13
                dim: true
            }
        }
        Accessible.role: Accessible.Button
        Accessible.name: header.chat.title || ""
        Accessible.description: header.chat.subtitle || ""
        Accessible.onPressAction: Ui.showInfo(header.chat.id)
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: Ui.showInfo(header.chat.id) }
    }
    Row {
        id: buttons
        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        spacing: 6
        IconButton { visible: header.callable; iconName: "video"; hint: qsTr("Video call"); onClicked: Ui.call(header.chat.id, header.chat.title, header.chat.group, true) }
        IconButton { visible: header.callable; iconName: "call"; iconSize: 22; hint: qsTr("Voice call"); onClicked: Ui.call(header.chat.id, header.chat.title, header.chat.group, false) }
        IconButton {
            iconName: "search"
            hint: qsTr("Search")
            onClicked: Ui.drawer === "search" ? Ui.closeDrawer() : Ui.drawer = "search"
        }
        IconButton {
            iconName: "more"
            hint: qsTr("Menu")
            onClicked: Ui.menu(Ui.chatEntries(header.chat, true, mapToItem(null, width, height + 4)), this, width, height + 4)
        }
    }
    Divider { anchors.bottom: parent.bottom; width: parent.width; visible: Theme.dark }
}
