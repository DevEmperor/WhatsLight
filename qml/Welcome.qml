import QtQuick
import WhatsLight

// Beside the list while no chat is open
Rectangle {
    color: Theme.dark ? Theme.surface : Theme.surfaceEmphasized

    Column {
        anchors.centerIn: parent
        spacing: 14
        Image { anchors.horizontalCenter: parent.horizontalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(112, 112) }
        Item { width: 1; height: 6 }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("WhatsLight for Linux"); size: 30; font.weight: Font.Light }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Choose a chat or start a new one"); size: 14.5; dim: true }
        Row {
            anchors.horizontalCenter: parent.horizontalCenter
            topPadding: 14
            spacing: 24
            Repeater {
                model: [{ icon: "chats", text: qsTr("New chat"), run: "newChat" }, { icon: "person-add", text: qsTr("New contact"), run: "newContact" }, { icon: "group-add", text: qsTr("New group"), run: "newGroup" }]
                Column {
                    id: entry
                    required property var modelData
                    spacing: 8
                    Rectangle {
                        width: 92
                        height: 78
                        radius: 16
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button
                        Accessible.name: entry.modelData.text
                        Accessible.onPressAction: Ui.push(entry.modelData.run)
                        Keys.onReturnPressed: Ui.push(entry.modelData.run)
                        Keys.onSpacePressed: Ui.push(entry.modelData.run)
                        color: hover.hovered || activeFocus ? Theme.surfaceSelected : Theme.dark ? Theme.surfaceElevated : Theme.surface
                        Icon { anchors.centerIn: parent; iconName: entry.modelData.icon; size: 26 }
                        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: Ui.push(entry.modelData.run) }
                    }
                    Label { anchors.horizontalCenter: parent.horizontalCenter; text: entry.modelData.text; size: 13.5; dim: true }
                }
            }
        }
    }
    Row {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 34 }
        spacing: 6
        Icon { iconName: "lock"; size: 15; anchors.verticalCenter: parent.verticalCenter }
        Label { text: qsTr("Your personal messages are end-to-end encrypted"); size: 13.5; dim: true }
    }
}
