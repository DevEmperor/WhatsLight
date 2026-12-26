import QtQuick
import WhatsLight

// All shortcuts in groups, taken from Commands.qml
Dialog {
    id: dialog

    property var given: ({})

    title: qsTr("Keyboard shortcuts")
    cancel: qsTr("Close")
    wide: 740

    Repeater {
        model: [
            { key: "chats", title: qsTr("Chats") }, { key: "messages", title: qsTr("Messages") }, { key: "writing", title: qsTr("Writing") },
            { key: "text", title: qsTr("Text") }, { key: "call", title: qsTr("In a call") }, { key: "app", title: qsTr("App") }
        ]
        Column {
            id: part
            required property var modelData
            width: parent.width
            topPadding: 8
            spacing: 6
            Label { text: part.modelData.title; size: 14; strong: true; color: Theme.link }
            Flow {
                width: parent.width
                Repeater {
                    model: Ui.commands.filter(entry => entry.group === part.modelData.key)
                    Item {
                        id: entry
                        required property var modelData
                        width: Math.floor(part.width / 2)
                        height: 34
                        Label { width: parent.width - keys.width - 44; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData.text; size: 14 }
                        KeyCaps { id: keys; anchors { right: parent.right; rightMargin: 30; verticalCenter: parent.verticalCenter } keys: entry.modelData.keys[0] }
                    }
                }
            }
        }
    }
}
