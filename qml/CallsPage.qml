import QtQuick
import WhatsLight

Item {
    PageHeader {
        id: header
        title: qsTr("Calls")
        actions: [
            IconButton { iconName: "call-link"; hint: qsTr("Join with a link"); onClicked: Ui.dialog("joinCall") },
            IconButton { iconName: "call-add"; hint: qsTr("New call"); onClicked: Ui.dialog("newCall") }
        ]
    }

    SmoothList {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: Core.calls
        delegate: Item {
            id: item
            required property var row
            width: ListView.view.width
            height: 74

            Rectangle {
                anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 }
                radius: 12
                color: hover.hovered ? Theme.surfaceHighlight : "transparent"
                Avatar { id: avatar; x: 10; anchors.verticalCenter: parent.verticalCenter; person: item.row.id; group: item.row.group }
                Column {
                    anchors { left: avatar.right; leftMargin: 14; right: buttons.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    spacing: 2
                    Label {
                        width: parent.width
                        text: item.row.title + (item.row.count > 1 ? " (" + item.row.count + ")" : "")
                        size: 16
                        color: item.row.missed ? Theme.negative : Theme.content
                    }
                    Row {
                        spacing: 4
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            iconName: item.row.missed ? "call-missed" : item.row.incoming ? "call-received" : "call-made"
                            size: 16
                            color: item.row.missed ? Theme.negative : Theme.accent
                        }
                        Label { text: item.row.text + ", " + item.row.time; size: 13.5; dim: true }
                    }
                }
                Row {
                    id: buttons
                    anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    IconButton { iconName: item.row.video ? "video" : "call"; tint: Theme.contentDim; hint: qsTr("Call again"); onClicked: Ui.call(item.row.id, item.row.title, item.row.group, item.row.video) }
                }
                HoverHandler { id: hover }
                TapHandler { onTapped: Ui.openChat(item.row.id) }
            }
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 72 }
            width: parent.width - 60
            visible: !Core.calls.count
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: qsTr("Your calls appear here")
            size: 14.5
            dim: true
        }
    }
}
