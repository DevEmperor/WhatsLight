import QtQuick
import WhatsLight

// Searches the open chat by words, kind, sender and day
Item {
    id: drawer

    property string kind: ""
    property string sender: ""
    property string senderName: ""
    property var day: null // a Date, or nothing for every day
    readonly property bool wanted: field.text !== "" || kind !== "" || sender !== "" || day !== null

    function search() {
        timer.stop()
        Core.send({ do: "search_chat", text: field.text, kind: kind, sender: sender, day: day ? Math.floor(new Date(day.getFullYear(), day.getMonth(), day.getDate(), 12).getTime() / 1000) : 0 })
    }

    DrawerHeader { id: header; title: qsTr("Search messages"); onClosed: Ui.closeDrawer() }
    SearchField {
        id: field
        anchors { top: header.bottom; left: parent.left; right: calendar.left; leftMargin: 20; rightMargin: 6 }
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
    IconButton {
        id: calendar
        anchors { right: parent.right; rightMargin: 14; verticalCenter: field.verticalCenter }
        iconName: "calendar"
        tint: drawer.day ? Theme.link : Theme.content
        hint: qsTr("Search by day")
        onClicked: days.open()
        DayPicker {
            id: days
            x: parent.width - width
            y: parent.height + 4
            chosen: drawer.day || new Date()
            latest: new Date()
            onPicked: day => { drawer.day = day; drawer.search() }
        }
    }
    Flickable {
        id: chips
        anchors { top: field.bottom; topMargin: 10; left: parent.left; right: parent.right }
        height: 32
        clip: true
        contentWidth: row.width + 40
        boundsBehavior: Flickable.StopAtBounds
        WheelHandler {
            acceptedDevices: PointerDevice.Mouse
            onWheel: event => chips.contentX = Math.max(0, Math.min(chips.contentWidth - chips.width, chips.contentX - event.angleDelta.y - event.angleDelta.x))
        }
        Row {
            id: row
            x: 20
            spacing: 8
            FilterChip {
                visible: drawer.day !== null
                text: drawer.day ? drawer.day.toLocaleDateString(Ui.locale, "d MMM yyyy") + "  ×" : ""
                chosen: true
                onClicked: { drawer.day = null; drawer.search() }
            }
            FilterChip {
                id: from
                visible: !!Ui.chat && Ui.chat.group
                text: drawer.sender ? qsTr("From %1").arg(drawer.senderName) + "  ×" : qsTr("From")
                chosen: drawer.sender !== ""
                onClicked: {
                    if (drawer.sender) {
                        drawer.sender = ""
                        return drawer.search()
                    }
                    const people = [{ id: Core.state.me.id, name: qsTr("You") }].concat(Ui.chat.members)
                    Ui.menu(people.slice(0, 200).map(person => ({ text: person.name, run: () => { drawer.sender = person.id; drawer.senderName = person.name; drawer.search() } })), from, 0, from.height + 4)
                }
            }
            Repeater {
                model: [
                    { name: "image", text: qsTr("Photos") }, { name: "video", text: qsTr("Videos") }, { name: "link", text: qsTr("Links") },
                    { name: "document", text: qsTr("Documents") }, { name: "voice", text: qsTr("Voice messages") }, { name: "audio", text: qsTr("Audio") },
                    { name: "gif", text: qsTr("GIFs") }, { name: "sticker", text: qsTr("Stickers") }, { name: "poll", text: qsTr("Polls") },
                    { name: "event", text: qsTr("Events") }, { name: "contact", text: qsTr("Contacts") }, { name: "location", text: qsTr("Locations") }
                ]
                FilterChip {
                    required property var modelData
                    text: modelData.text
                    chosen: drawer.kind === modelData.name
                    onClicked: { drawer.kind = chosen ? "" : modelData.name; drawer.search() }
                }
            }
        }
    }
    SmoothList {
        anchors { top: chips.bottom; topMargin: 10; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: drawer.wanted ? Core.found : null
        delegate: Item {
            id: item
            required property var row
            width: ListView.view.width
            height: text.implicitHeight + 44
            activeFocusOnTab: true
            Accessible.role: Accessible.ListItem
            Accessible.name: row.text || ""
            Accessible.description: [row.title, row.time].filter(part => part).join(", ")
            Accessible.onPressAction: Core.send({ do: "go_to", message: row.message })
            Keys.onReturnPressed: Core.send({ do: "go_to", message: row.message })
            Rectangle { anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 } radius: 12; color: hover.hovered || item.activeFocus ? Theme.surfaceHighlight : "transparent" }
            Label { x: 24; y: 10; width: parent.width - 48; text: (item.row.time || "") + (Ui.chat && Ui.chat.group && item.row.title ? "  •  " + item.row.title : ""); size: 12.5; dim: true }
            Label {
                id: text
                x: 24
                y: 30
                width: parent.width - 48
                textFormat: Text.StyledText
                wrapMode: Text.Wrap
                maximumLineCount: 3
                text: Ui.marked(item.row.text || "", item.row.found || [])
                size: 14.2
            }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "go_to", message: item.row.message }) }
        }
        Paragraph {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 60 }
            width: parent.width - 60
            horizontalAlignment: Text.AlignHCenter
            visible: !drawer.wanted || !Core.found.count
            text: drawer.wanted ? qsTr("No messages found") : qsTr("Search for messages with %1").arg(Ui.chat ? Ui.chat.title : "")
            size: 14.5
            dim: true
        }
    }
}
