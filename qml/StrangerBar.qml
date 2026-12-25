import QtQuick
import WhatsLight

// Below the header of a chat with somebody who is not in the address book
Rectangle {
    id: bar

    readonly property var chat: Ui.chat
    // Closed by the user, until the app starts again
    property var closed: ({})
    readonly property bool shown: !!chat && chat.stranger && !chat.bot && !chat.blocked && !closed[chat.id]

    height: shown ? 50 : 0
    visible: shown
    color: Theme.surface

    Rectangle { width: parent.width; height: 1; color: Theme.divider }
    Icon { x: 24; anchors.verticalCenter: parent.verticalCenter; iconName: "person"; size: 20 }
    Label {
        x: 56
        width: buttons.x - x - 12
        anchors.verticalCenter: parent.verticalCenter
        text: qsTr("This person is not in your contacts")
        size: 14.2
        dim: true
    }
    Row {
        id: buttons
        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
        spacing: 4
        Repeater {
            model: [
                { text: qsTr("Block"), danger: true, run: () => Ui.dialog("block", { chat: bar.chat.id, title: bar.chat.title }) },
                { text: qsTr("Add contact"), danger: false, run: () => Ui.dialog("saveContact", { id: bar.chat.id, name: bar.chat.title.replace(/^~/, ""), phone: "" }) }
            ]
            Item {
                id: button
                required property var modelData
                width: name.implicitWidth + 28
                height: 34
                Rectangle { anchors.fill: parent; radius: 17; color: Theme.hover; visible: hover.hovered }
                Label { id: name; anchors.centerIn: parent; text: button.modelData.text; size: 14; strong: true; color: button.modelData.danger ? Theme.negative : Theme.link }
                HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: button.modelData.run() }
            }
        }
        IconButton {
            width: 34
            height: 34
            iconName: "close"
            iconSize: 18
            tint: Theme.contentDim
            hint: qsTr("Close")
            onClicked: bar.closed = Object.assign({}, bar.closed, { [bar.chat.id]: true })
        }
    }
}
