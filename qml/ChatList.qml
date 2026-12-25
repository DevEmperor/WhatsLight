import QtQuick
import WhatsLight

// Chats, archived chats and channels with search and filters
Item {
    id: page

    property string kind: "chats"
    readonly property var counts: Core.state.counts
    readonly property string filter: Ui.settings ? Ui.settings.filter : "all"

    function focusSearch() {
        search.forceActiveFocus()
        search.selectAll()
    }
    // Next or previous chat, for the keyboard
    function step(by) {
        let index = Ui.chat ? Core.chats.find(Ui.chat.id) : -1
        index += by
        while (index >= 0 && index < Core.chats.count && Core.chats.at(index).kind === "heading")
            index += by
        if (index >= 0 && index < Core.chats.count)
            open(Core.chats.at(index))
    }
    function open(row) {
        if (row.id)
            Ui.openChat(row.id, row.message)
    }

    PageHeader {
        id: header
        title: page.kind === "archived" ? qsTr("Archived") : page.kind === "channels" ? qsTr("Channels") : qsTr("Chats")
        back: page.kind === "archived"
        onBackClicked: Ui.pop()
        actions: [
            IconButton {
                visible: page.kind === "chats"
                iconName: "new-chat"
                hint: qsTr("New chat")
                onClicked: Ui.push("newChat")
            },
            IconButton {
                visible: page.kind === "chats"
                iconName: "more"
                hint: qsTr("Menu")
                onClicked: Ui.menu([
                    { icon: "group-add", text: qsTr("New group"), run: () => Ui.push("newGroup") },
                    { icon: "star", text: qsTr("Starred messages"), run: () => Ui.push("starred") },
                    { icon: "mail-read", text: qsTr("Mark all as read"), run: () => Ui.dialog("markAllRead") },
                    { icon: "archive", text: qsTr("Archived"), run: () => Ui.push("archived") },
                    { separator: true },
                    { icon: "logout", text: qsTr("Log out"), danger: true, run: () => Ui.dialog("unlink") }
                ], this, width, height + 4)
            }
        ]
    }

    SearchField {
        id: search
        visible: page.kind === "chats"
        anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search or start a new chat")
        onTextChanged: searchTimer.restart()
        onCleared: { searchTimer.stop(); Core.send({ do: "search", text: "" }) }
        Keys.onDownPressed: page.step(1)
        Keys.onReturnPressed: {
            for (let i = 0; i < Core.chats.count; ++i) {
                if (Core.chats.at(i).kind !== "heading") {
                    page.open(Core.chats.at(i))
                    break
                }
            }
        }
        Timer { id: searchTimer; interval: 90; onTriggered: Core.send({ do: "search", text: search.text }) }
    }

    Flickable {
        id: chips
        visible: page.kind === "chats" && !search.text
        anchors { top: search.bottom; topMargin: visible ? 10 : 0; left: parent.left; right: parent.right }
        height: visible ? 32 : 0
        contentWidth: chipRow.width + 40
        boundsBehavior: Flickable.StopAtBounds
        Row {
            id: chipRow
            x: 20
            spacing: 8
            Repeater {
                model: [
                    { name: "all", text: qsTr("All"), count: 0 },
                    { name: "unread", text: qsTr("Unread"), count: page.counts ? page.counts.chats : 0 },
                    { name: "favorites", text: qsTr("Favorites"), count: page.counts ? page.counts.favorites : 0 },
                    { name: "groups", text: qsTr("Groups"), count: page.counts ? page.counts.groups : 0 }
                ]
                Rectangle {
                    id: chip
                    required property var modelData
                    readonly property bool active: page.filter === modelData.name
                    width: name.implicitWidth + 24
                    height: 32
                    radius: 16
                    color: active ? Theme.accentDim : chipHover.hovered ? Theme.surfaceHighlight : "transparent"
                    border { width: active ? 0 : 1; color: Theme.divider }
                    Label {
                        id: name
                        anchors.centerIn: parent
                        text: chip.modelData.text + (chip.modelData.count ? " " + chip.modelData.count : "")
                        size: 14
                        strong: true
                        color: chip.active ? Theme.accentEmphasized : Theme.contentDim
                    }
                    HoverHandler { id: chipHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: Ui.set("filter", chip.modelData.name) }
                }
            }
        }
    }

    Loader {
        id: notice
        anchors { top: page.kind === "chats" ? chips.bottom : header.bottom; topMargin: active ? 10 : 0; left: parent.left; leftMargin: 20; right: parent.right; rightMargin: 20 }
        active: !!Core.state.link && !!Core.state.link.linked && (Core.state.link.state !== "connected" || Core.state.link.syncing) && Core.state.link.state !== "starting"
        sourceComponent: ConnectionNotice {}
    }

    Item {
        id: archivedRow
        anchors { top: notice.bottom; topMargin: 6; left: parent.left; right: parent.right }
        height: visible ? 48 : 0
        visible: page.kind === "chats" && !search.text && page.filter === "all" && !!page.counts && page.counts.archivedChats > 0
        Rectangle {
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
            radius: 12
            color: archivedHover.hovered ? Theme.surfaceHighlight : "transparent"
        }
        Icon { x: 34; anchors.verticalCenter: parent.verticalCenter; iconName: "archive"; size: 21; color: Theme.link }
        Label { x: 83; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Archived"); size: 16 }
        Label {
            anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter }
            text: page.counts && page.counts.archived ? page.counts.archived : ""
            size: 12
            strong: true
            color: Theme.link
        }
        HoverHandler { id: archivedHover }
        TapHandler { onTapped: Ui.push("archived") }
    }

    SmoothList {
        id: list
        anchors { top: archivedRow.bottom; topMargin: 2; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: Core.chats
        delegate: ChatRow {
            width: ListView.view.width
            onClicked: page.open(row)
        }
        move: Transition { NumberAnimation { property: "y"; duration: 160; easing.type: Easing.OutCubic } }
        displaced: Transition { NumberAnimation { property: "y"; duration: 160; easing.type: Easing.OutCubic } }

        Column {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 72 }
            width: parent.width - 60
            spacing: 8
            visible: !Core.chats.count
            Label {
                width: parent.width
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: search.text ? qsTr("No chats, contacts or messages found")
                      : page.kind === "archived" ? qsTr("No archived chats")
                      : page.kind === "channels" ? qsTr("Channels you follow on your phone appear here")
                      : page.filter === "unread" ? qsTr("No unread chats")
                      : page.filter === "favorites" ? qsTr("Add people and groups to your favorites from their menu")
                      : page.filter === "groups" ? qsTr("No groups")
                      : Core.state.link && Core.state.link.syncing ? qsTr("Your chats are on their way") : qsTr("No chats")
                size: 14.5
                dim: true
            }
        }
    }
}
