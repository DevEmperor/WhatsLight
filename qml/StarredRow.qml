import QtQuick
import WhatsLight

// A starred message with who wrote it and as many lines as say what it is about
Item {
    id: item

    required property var row
    // The chat it lies in
    property string chat: row.id || ""

    height: Math.max(72, words.implicitHeight + 26)
    activeFocusOnTab: true
    Accessible.role: Accessible.ListItem
    Accessible.name: [row.title, row.text, row.time].filter(part => part).join(", ")
    Accessible.onPressAction: show()
    Keys.onReturnPressed: show()
    Keys.onSpacePressed: show()

    function show() { Ui.openChat(chat, row.message) }

    Rectangle {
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
                    Icon { anchors.verticalCenter: parent.verticalCenter; iconName: "star-filled"; size: 13 }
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
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: item.show() }
        TapHandler {
            acceptedButtons: Qt.RightButton
            onTapped: point => Ui.menu([
                { icon: "chats", text: qsTr("Go to message"), run: () => item.show() },
                { icon: "star-off", text: qsTr("Unstar"), run: () => Core.send({ do: "star", messages: [item.row.message], on: false }) }
            ], parent, point.position.x, point.position.y)
        }
    }
}
