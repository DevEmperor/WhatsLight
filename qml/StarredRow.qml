import QtQuick
import WhatsLight

// A message somebody keeps, with who wrote it, as many lines as say what it is about, its reminder and its tags
Item {
    id: item

    required property var row
    // The chat it lies in
    property string chat: row.id || ""
    readonly property var marks: row.marks || []

    height: Math.max(72, words.implicitHeight + 26)
    activeFocusOnTab: true
    Accessible.role: Accessible.ListItem
    Accessible.name: [row.title, row.text, row.time, row.reminder ? qsTr("Reminder: %1").arg(row.reminder) : ""].concat(marks.map(mark => qsTr("Tag %1").arg(mark.name))).filter(part => part).join(", ")
    Accessible.onPressAction: show()
    Keys.onReturnPressed: show()
    Keys.onSpacePressed: show()
    Keys.onMenuPressed: showMenu(ground, width / 2, height / 2)

    function show() { Ui.openChat(chat, row.message) }
    function showMenu(from, x, y) {
        const { message, starred, reminder, due, come_back } = row
        const chat = item.chat
        const point = from.mapToItem(null, x, y)
        // The reminder of a whole chat
        if (!message)
            return Ui.menu([
                { icon: "chats", text: qsTr("Open chat"), run: () => Ui.openChat(chat) },
                { icon: "alarm", text: qsTr("Reminder"), run: () => Ui.remindMenu("", chat, come_back, point) }
            ], from, x, y)
        const tagged = [{ id: message, marks: marks.map(mark => mark.id) }]
        const known = reminder ? { time: reminder, due: due, at: row.at || 0 } : null
        Ui.menu([
            { icon: "chats", text: qsTr("Go to message"), run: () => Ui.openChat(chat, message) },
            { icon: "alarm", text: known ? qsTr("Reminder") : qsTr("Remind me"), run: () => Ui.remindMenu(message, chat, known, point) },
            { icon: "tag", text: qsTr("Tag"), run: () => Ui.tagMenu(tagged, point) },
            starred ? { icon: "star-off", text: qsTr("Unstar"), run: () => Core.send({ do: "star", messages: [message], on: false }) }
                    : { icon: "star", text: qsTr("Star"), run: () => Core.send({ do: "star", messages: [message], on: true }) }
        ], from, x, y)
    }

    Rectangle {
        id: ground
        anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 }
        radius: 12
        color: hover.hovered ? Theme.surfaceHighlight : "transparent"
        border { width: item.activeFocus ? 2 : 0; color: Theme.accent }

        Avatar {
            x: 10
            y: 12
            size: 40
            person: item.row.id || ""
            group: !!item.row.group
            symbol: item.row.channel ? "channels" : group ? "group-filled" : "person-filled"
        }
        Column {
            id: words
            x: 64
            y: 12
            width: parent.width - x - 14
            spacing: 3

            Item {
                width: parent.width
                height: title.height
                Label { id: title; width: parent.width - side.width - 8; text: item.row.title || ""; size: 15; strong: true }
                Row {
                    id: side
                    anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    spacing: 5
                    Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!item.row.starred; iconName: "star-filled"; size: 13 }
                    Label { anchors.verticalCenter: parent.verticalCenter; text: item.row.time || ""; size: 12; dim: true }
                }
            }
            Row {
                width: parent.width
                spacing: 4
                Icon { id: symbol; visible: iconName !== ""; iconName: Ui.symbolIcon(item.row.symbol); size: 17 }
                Label {
                    width: parent.width - (symbol.visible ? symbol.width + 4 : 0)
                    text: item.row.text || ""
                    size: 14
                    color: Theme.contentDimSolid
                    wrapMode: Text.Wrap
                    maximumLineCount: 4
                }
            }
            Row {
                visible: !!item.row.reminder
                topPadding: 2
                spacing: 5
                Icon { anchors.verticalCenter: when.verticalCenter; iconName: "alarm"; size: 16; color: when.color }
                Label { id: when; text: item.row.reminder || ""; size: 13; strong: !!item.row.due; color: item.row.due ? Theme.link : Theme.contentDimSolid }
            }
            Row {
                visible: item.marks.length > 0
                width: parent.width
                topPadding: 3
                spacing: 4
                clip: true
                Repeater {
                    model: item.marks
                    TagLabel { required property var modelData; enabled: false; text: modelData.name; colour: modelData.colour; most: 110 }
                }
            }
            Row {
                visible: !!item.row.due
                topPadding: 5
                bottomPadding: 2
                spacing: 8
                PushButton { outlined: true; implicitHeight: 32; text: qsTr("Done"); onClicked: Ui.remind(item.row.message, item.chat, 0) }
                PushButton { flat: true; implicitHeight: 32; text: qsTr("In an hour"); onClicked: Core.send({ do: "remind_later", message: item.row.message, chat: item.chat }) }
            }
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: item.show() }
        TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => item.showMenu(parent, point.position.x, point.position.y) }
    }
}
