import QtQuick
import WhatsLight

Item {
    id: drawer

    property int day: 0

    function search() { Core.send({ do: "search_chat", text: field.text, day: day }) }

    DrawerHeader { id: header; title: qsTr("Search messages"); onClosed: Ui.closeDrawer() }
    SearchField {
        id: field
        anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search")
        onTextChanged: timer.restart()
        Component.onCompleted: forceActiveFocus()
        Timer { id: timer; interval: 120; onTriggered: drawer.search() }
        Keys.onReturnPressed: {
            for (let i = 0; i < Core.found.count; ++i) {
                if (Core.found.at(i).message)
                    return Core.send({ do: "go_to", message: Core.found.at(i).message })
            }
        }
        Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape
        Keys.onEscapePressed: Ui.closeDrawer()
    }
    SmoothList {
        anchors { top: field.bottom; topMargin: 12; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: field.text ? Core.found : null
        delegate: Item {
            id: item
            required property var row
            width: ListView.view.width
            height: text.implicitHeight + 44
            Rectangle { anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 } radius: 12; color: hover.hovered ? Theme.surfaceHighlight : "transparent" }
            Label { x: 24; y: 10; text: item.row.time || ""; size: 12.5; dim: true }
            Label {
                id: text
                x: 24
                y: 30
                width: parent.width - 48
                textFormat: Text.StyledText
                wrapMode: Text.Wrap
                maximumLineCount: 3
                text: Ui.marked(item.row.sender ? item.row.sender + " " : "", []) + Ui.marked(item.row.text || "", item.row.found || [])
                size: 14.2
            }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "go_to", message: item.row.message }) }
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 60 }
            width: parent.width - 60
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            visible: !field.text || !Core.found.count
            text: field.text ? qsTr("No messages found") : qsTr("Search for messages with %1").arg(Ui.chat ? Ui.chat.title : "")
            size: 14.5
            dim: true
        }
    }
}
