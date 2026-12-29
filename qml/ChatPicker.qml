import QtQuick
import WhatsLight

// Replaces the title of the chat list while several chats are chosen
Item {
    id: bar

    readonly property var ids: Object.keys(Ui.picked)
    readonly property var rows: ids.map(id => Ui.picked[id])
    readonly property bool some: ids.length > 0

    // text names the result, back is the request that undoes it
    function run(request, text, back) {
        Core.send({ do: "several", chats: ids, request: request, text: text, back: back || null })
        Ui.stopPicking()
    }

    IconButton { id: cross; x: 14; anchors.verticalCenter: parent.verticalCenter; iconName: "close"; hint: qsTr("Cancel"); onClicked: Ui.stopPicking() }
    Label { anchors { left: cross.right; leftMargin: 10; right: tools.left; verticalCenter: parent.verticalCenter } text: qsTr("%1 selected").arg(bar.ids.length); size: 16 }
    Row {
        id: tools
        anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
        IconButton {
            readonly property bool on: bar.rows.some(row => !row.archived)
            enabled: bar.some
            iconName: on || !bar.some ? "archive" : "unarchive"
            hint: on || !bar.some ? qsTr("Archive") : qsTr("Unarchive")
            onClicked: bar.run({ do: "archive", on: on }, on ? qsTr("%n chats archived", "Chat archived", bar.ids.length) : qsTr("%n chats unarchived", "Chat unarchived", bar.ids.length), { do: "archive", on: !on })
        }
        IconButton {
            readonly property bool on: bar.rows.some(row => row.unread > 0 || row.marked)
            enabled: bar.some
            iconName: on || !bar.some ? "mail-read" : "mail-unread"
            hint: on || !bar.some ? qsTr("Mark as read") : qsTr("Mark as unread")
            onClicked: bar.run({ do: on ? "mark_read" : "mark_unread" }, "")
        }
        IconButton { enabled: bar.some; iconName: "list"; hint: qsTr("Add to lists"); onClicked: { Ui.dialog("lists", { chats: bar.ids, title: bar.rows[0].title }); Ui.stopPicking() } }
        IconButton {
            enabled: bar.some
            iconName: "more"
            hint: qsTr("More")
            onClicked: {
                const ids = bar.ids
                const muted = bar.rows.every(row => row.muted)
                const pinned = bar.rows.every(row => row.pinned)
                const favorite = bar.rows.every(row => row.favorite)
                Ui.menu([
                    { icon: "pin", text: pinned ? qsTr("Unpin") : qsTr("Pin"), run: () => bar.run({ do: "pin", on: !pinned }, "") },
                    { icon: muted ? "notifications" : "mute", text: muted ? qsTr("Unmute") : qsTr("Mute always"), run: () => bar.run(muted ? { do: "mute" } : { do: "mute", seconds: 0 }, muted ? "" : qsTr("%n chats muted", "Chat muted", bar.ids.length), { do: "mute" }) },
                    { icon: favorite ? "heart-filled" : "heart", text: favorite ? qsTr("Remove from favorites") : qsTr("Add to favorites"), run: () => bar.run({ do: "favorite", on: !favorite }, "") },
                    { separator: true },
                    { icon: "delete", text: qsTr("Delete"), danger: true, run: () => Ui.dialog("deleteChats", { chats: ids }) }
                ], this, width, height + 4)
            }
        }
    }
}
