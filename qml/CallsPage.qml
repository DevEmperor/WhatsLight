import QtQuick
import WhatsLight

Item {
    id: page

    property bool missed: false
    readonly property bool searching: field.text.trim() !== ""

    function find() { Core.send({ do: "find_calls", text: field.text, missed: missed }) }
    function callMenu(row, item, x, y) {
        const entries = [
            { icon: "call", text: qsTr("Voice call"), run: () => Ui.call(row.id, row.title, row.group, false) },
            { icon: "video", text: qsTr("Video call"), run: () => Ui.call(row.id, row.title, row.group, true) },
            { icon: "chats", text: qsTr("Open chat"), run: () => Ui.openChat(row.id) }
        ]
        if (row.kind === "call")
            entries.push({ separator: true }, { icon: "delete", text: qsTr("Remove from the list"), danger: true, run: () => Core.send({ do: "forget_calls", messages: row.messages }) })
        Ui.menu(entries, item, x, y)
    }

    onMissedChanged: find()
    Component.onDestruction: Core.send({ do: "find_calls" })

    PageHeader {
        id: header
        title: qsTr("Calls")
        actions: [
            IconButton { iconName: "call-add"; hint: qsTr("New call"); onClicked: Ui.dialog("newCall") },
            IconButton {
                id: more
                iconName: "more"
                hint: qsTr("Menu")
                onClicked: Ui.menu([
                    { icon: "call-link", text: qsTr("New call link"), run: () => Ui.dialog("newCallLink") },
                    { icon: "link", text: qsTr("Join with a link"), run: () => Ui.dialog("joinCall") },
                    { icon: "calendar", text: qsTr("Schedule a call"), run: () => Ui.dialog("person", { title: qsTr("Schedule a call with"), chats: true, run: person => { Ui.openChat(person.id); Qt.callLater(() => Ui.dialog("newEvent", { call: "video" })) } }) },
                    { separator: true },
                    { icon: "clear-chat", text: qsTr("Clear call history"), danger: true, run: () => Ui.dialog("clearCalls") }
                ], more, more.width, more.height + 4)
            }
        ]
    }

    SearchField {
        id: field
        anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search calls")
        onTextChanged: page.find()
        Keys.onReturnPressed: if (Core.calls.count) Ui.openChat(Core.calls.at(0).id)
    }
    Row {
        id: chips
        anchors { top: field.bottom; topMargin: 10; left: parent.left; leftMargin: 20 }
        spacing: 8
        FilterChip { text: qsTr("All"); chosen: !page.missed; onClicked: page.missed = false }
        FilterChip { text: qsTr("Missed"); chosen: page.missed; onClicked: page.missed = true }
    }

    SmoothList {
        anchors { top: chips.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: Core.calls
        delegate: Item {
            id: item
            required property var row
            readonly property bool heading: row.kind === "heading"
            readonly property bool favorite: row.kind === "favorite"
            width: ListView.view.width
            height: heading ? 40 : favorite ? 66 : 74
            Accessible.role: heading ? Accessible.Heading : Accessible.ListItem
            Accessible.name: row.title || ""
            Accessible.description: heading || favorite ? "" : [row.missed ? qsTr("Missed") : row.incoming ? qsTr("Incoming") : qsTr("Outgoing"), row.text, row.time].filter(part => part).join(", ")
            Accessible.onPressAction: if (!heading) Ui.openChat(row.id)

            Label { visible: item.heading; x: 24; anchors.verticalCenter: parent.verticalCenter; text: item.row.title || ""; size: 14; strong: true; dim: true }
            Rectangle {
                anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 }
                visible: !item.heading
                radius: 12
                color: hover.hovered ? Theme.surfaceHighlight : "transparent"
                Avatar { id: avatar; x: 10; anchors.verticalCenter: parent.verticalCenter; person: item.row.id || ""; group: !!item.row.group }
                Column {
                    anchors { left: avatar.right; leftMargin: 14; right: buttons.left; rightMargin: 4; verticalCenter: parent.verticalCenter }
                    spacing: 2
                    Label {
                        width: parent.width
                        text: (item.row.title || "") + (item.row.count > 1 ? " (" + item.row.count + ")" : "")
                        size: 16
                        color: item.row.missed ? Theme.negative : Theme.content
                    }
                    Row {
                        width: parent.width
                        visible: !item.favorite
                        spacing: 4
                        Icon {
                            anchors.verticalCenter: parent.verticalCenter
                            iconName: item.row.missed ? "call-missed" : item.row.incoming ? "call-received" : "call-made"
                            size: 16
                            color: item.row.missed ? Theme.negative : Theme.accent
                        }
                        Label { width: parent.width - 20; text: item.row.text + ", " + item.row.time; size: 13.5; dim: true }
                    }
                }
                Row {
                    id: buttons
                    anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                    IconButton { visible: item.favorite; iconName: "video"; tint: Theme.contentDim; hint: qsTr("Video call"); onClicked: Ui.call(item.row.id, item.row.title, item.row.group, true) }
                    IconButton {
                        iconName: item.row.video ? "video" : "call"
                        tint: Theme.contentDim
                        hint: item.favorite ? qsTr("Voice call") : qsTr("Call again")
                        onClicked: Ui.call(item.row.id, item.row.title, item.row.group, !!item.row.video)
                    }
                }
                HoverHandler { id: hover }
                TapHandler { onTapped: Ui.openChat(item.row.id) }
                TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => page.callMenu(item.row, item, point.position.x + 10, point.position.y) }
            }
        }
        EmptyNote {
            anchors.fill: parent
            visible: !Core.calls.count
            iconName: page.searching ? "search" : page.missed ? "call-missed" : "call"
            title: page.searching ? qsTr("No calls found") : page.missed ? qsTr("No missed calls") : qsTr("No calls yet")
            text: page.searching ? qsTr("Try another name or number") : page.missed ? qsTr("Calls you did not answer appear here") : qsTr("Your calls appear here")
        }
    }
}
