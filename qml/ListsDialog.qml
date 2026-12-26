import QtQuick
import WhatsLight

// All lists: their order, names and chats. With given.chats it is where these chats are put into lists.
Dialog {
    id: dialog

    property var given: ({}) // {chats, title}
    readonly property var chats: given.chats || []
    readonly property var lists: Ui.more.lists

    function move(from, by) {
        const ids = lists.map(list => list.id)
        ids.splice(from + by, 0, ids.splice(from, 1)[0])
        Core.send({ do: "order_lists", ids: ids })
    }

    title: chats.length > 1 ? qsTr("Add %1 chats to lists").arg(chats.length) : chats.length ? qsTr("Add %1 to lists").arg(given.title) : qsTr("Lists")
    text: lists.length ? "" : qsTr("There are no lists yet. A list keeps chats together that belong together, such as work, family or a project.")
    cancel: qsTr("Close")

    Repeater {
        model: dialog.lists
        Item {
            id: entry
            required property var modelData
            required property int index
            readonly property bool all: dialog.chats.length > 0 && dialog.chats.every(chat => modelData.chats.includes(chat))
            width: parent.width
            height: 54
            activeFocusOnTab: true
            Accessible.role: dialog.chats.length ? Accessible.CheckBox : Accessible.Button
            Accessible.name: modelData.name
            Accessible.checkable: dialog.chats.length > 0
            Accessible.checked: all
            Accessible.onPressAction: choose()
            Accessible.onToggleAction: choose()
            Keys.onSpacePressed: choose()
            function choose() {
                if (!dialog.chats.length)
                    return Ui.dialog("list", modelData)
                for (const chat of dialog.chats)
                    Core.send({ do: "put_in_list", id: modelData.id, chat: chat, on: !all })
            }

            Rectangle { anchors { fill: parent; leftMargin: -10; rightMargin: -10 } radius: 12; color: hover.hovered || entry.activeFocus ? Theme.surfaceHighlight : "transparent" }
            CheckMark { id: box; visible: dialog.chats.length > 0; anchors.verticalCenter: parent.verticalCenter; checked: entry.all }
            Icon { visible: !box.visible; anchors.verticalCenter: parent.verticalCenter; iconName: "list"; size: 22 }
            Column {
                x: 36
                width: parent.width - x - 130
                anchors.verticalCenter: parent.verticalCenter
                Label { width: parent.width; text: entry.modelData.name; size: 15.5 }
                Label { text: entry.modelData.chats.length === 1 ? qsTr("1 chat") : qsTr("%1 chats").arg(entry.modelData.chats.length); size: 13; dim: true }
            }
            HoverHandler { id: hover }
            TapHandler { onTapped: entry.choose() }
            Row {
                anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                visible: !dialog.chats.length
                IconButton { iconName: "arrow-back"; rotation: 90; iconSize: 19; enabled: entry.index > 0; hint: qsTr("Move %1 up").arg(entry.modelData.name); onClicked: dialog.move(entry.index, -1) }
                IconButton { iconName: "arrow-back"; rotation: -90; iconSize: 19; enabled: entry.index < dialog.lists.length - 1; hint: qsTr("Move %1 down").arg(entry.modelData.name); onClicked: dialog.move(entry.index, 1) }
                IconButton { iconName: "delete"; iconSize: 19; hint: qsTr("Delete list %1").arg(entry.modelData.name); onClicked: Ui.dialog("deleteList", entry.modelData) }
            }
        }
    }
    PersonRow {
        width: parent.width
        margin: -10
        iconName: "add"
        title: qsTr("New list")
        onClicked: Ui.dialog("list", { chats: dialog.chats })
    }
}
