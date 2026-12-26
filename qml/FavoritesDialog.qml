import QtQuick
import WhatsLight

// The favorites in their order, which the phone gets too
Dialog {
    id: dialog

    property var given: ({})
    readonly property var chats: Ui.more.favorites || []

    function move(from, by) {
        const ids = chats.map(chat => chat.id)
        ids.splice(from + by, 0, ids.splice(from, 1)[0])
        Core.send({ do: "order_favorites", ids: ids })
    }

    title: qsTr("Favorites")
    text: chats.length ? "" : qsTr("Add people and groups to your favorites from their menu")
    cancel: qsTr("Close")

    Repeater {
        model: dialog.chats
        Item {
            id: entry
            required property var modelData
            required property int index
            width: parent.width
            height: 60
            Accessible.role: Accessible.ListItem
            Accessible.name: modelData.title

            Avatar { anchors.verticalCenter: parent.verticalCenter; size: 42; person: entry.modelData.id; group: entry.modelData.group }
            Label { x: 56; width: parent.width - x - 130; anchors.verticalCenter: parent.verticalCenter; text: entry.modelData.title; size: 15.5 }
            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                IconButton { iconName: "arrow-back"; rotation: 90; iconSize: 19; enabled: entry.index > 0; hint: qsTr("Move %1 up").arg(entry.modelData.title); onClicked: dialog.move(entry.index, -1) }
                IconButton { iconName: "arrow-back"; rotation: -90; iconSize: 19; enabled: entry.index < dialog.chats.length - 1; hint: qsTr("Move %1 down").arg(entry.modelData.title); onClicked: dialog.move(entry.index, 1) }
                IconButton { iconName: "close"; iconSize: 19; hint: qsTr("Remove %1 from favorites").arg(entry.modelData.title); onClicked: Core.send({ do: "favorite", chat: entry.modelData.id, on: false }) }
            }
        }
    }
}
