import QtQuick
import WhatsLight

// Chats, archived or locked chats and channels, with search, filters and lists
Item {
    id: page

    property string kind: "chats" // "chats", "archived", "locked" or "channels"
    property string searchKind: ""
    readonly property var counts: Core.state.counts
    readonly property string filter: Ui.settings ? Ui.settings.filter : "all"
    readonly property var lists: Ui.more.lists
    readonly property bool searching: kind === "chats" && (search.text !== "" || searchKind !== "" || search.activeFocus)
    // Only the pictures are left when somebody has hidden the list. The search gets its room as long as it is in use.
    property bool narrow: false
    property bool sought: false
    onSearchingChanged: if (!searching) sought = false

    function focusSearch() {
        sought = true
        search.forceActiveFocus()
        search.selectAll()
    }
    function favoritesMenu(item) {
        Ui.menu([{ icon: "drag", text: qsTr("Change the order"), run: () => Ui.dialog("favorites") }], item, 0, item.height + 4)
    }
    function answeredMenu(item) {
        if (counts && counts.unanswered)
            Ui.menu([{ icon: "check", text: qsTr("No answer needed in all"), run: () => Core.send({ do: "no_answer", on: true }) }], item, 0, item.height + 4)
    }
    function runSearch() {
        searchTimer.stop()
        Core.send({ do: "search", text: search.text, kind: searchKind })
    }
    function endSearch() {
        search.clear()
        searchKind = ""
        runSearch()
    }
    function leaveSearch() {
        endSearch()
        search.focus = false
        sought = false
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
    // Chat number 1 to 9 of the list
    function openAt(number) {
        for (let i = 0; i < Core.chats.count; ++i)
            if (Core.chats.at(i).kind === "chat" && --number === 0)
                return open(Core.chats.at(i))
    }
    function open(row) {
        if (Ui.picking)
            return Ui.pick(row)
        if (row.id)
            Ui.openChat(row.id, row.message)
    }
    function showLocked() {
        if (Ui.more.lockedOpen)
            Ui.push("locked")
        else if (Ui.settings.chat_lock)
            Ui.dialog("code", { kind: "chat_lock", ask: true, done: () => Ui.push("locked") })
        else
            Ui.dialog("code", { kind: "chat_lock", done: () => Ui.dialog("code", { kind: "chat_lock", ask: true, done: () => Ui.push("locked") }) })
    }
    function listMenu(list, item) {
        Ui.menu([
            { icon: "edit", text: qsTr("Edit list"), run: () => Ui.dialog("list", list) },
            { icon: "list", text: qsTr("All lists"), run: () => Ui.dialog("lists") },
            { separator: true },
            { icon: "delete", text: qsTr("Delete list"), danger: true, run: () => Ui.dialog("deleteList", list) }
        ], item, 0, item.height + 4)
    }

    // A filter whose list was deleted on the phone shows nothing
    onListsChanged: if (filter.startsWith("list ") && !lists.some(list => "list " + list.id === filter)) Ui.set("filter", "all")

    Column {
        id: rail
        visible: page.narrow
        width: parent.width
        topPadding: 12
        spacing: 4
        IconButton { anchors.horizontalCenter: parent.horizontalCenter; iconName: "list-show"; hint: qsTr("Show chat list"); onClicked: Ui.showList(true) }
        IconButton { anchors.horizontalCenter: parent.horizontalCenter; iconName: "search"; hint: qsTr("Search"); onClicked: page.focusSearch() }
        Icon {
            anchors.horizontalCenter: parent.horizontalCenter
            visible: notice.wanted
            iconName: notice.syncing ? "" : "cloud-off"
            size: 22
            Ring { size: 22; thickness: 2.4; visible: notice.syncing; percent: notice.link.percent || -1; color: Theme.accentEmphasized }
            Accessible.role: Accessible.StaticText
            Accessible.name: notice.syncing ? qsTr("Your chats are on their way") : qsTr("Not connected")
        }
    }

    PageHeader {
        id: header
        visible: !Ui.picking && !page.narrow
        title: page.kind === "archived" ? qsTr("Archived") : page.kind === "locked" ? qsTr("Locked chats") : page.kind === "channels" ? qsTr("Channels") : qsTr("Chats")
        back: page.kind === "archived" || page.kind === "locked"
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
                    { icon: "star", text: qsTr("Starred messages"), run: () => Ui.showKept("") },
                    { icon: "alarm", text: qsTr("Reminders"), note: Core.state.keep && Core.state.keep.reminders ? String(Core.state.keep.reminders) : "", run: () => Ui.showKept("reminders") },
                    { icon: "select", text: qsTr("Select chats"), run: () => { Ui.picking = true } },
                    { icon: "list", text: qsTr("Lists"), run: () => Ui.dialog("lists") },
                    { icon: "mail-read", text: qsTr("Mark all as read"), run: () => Ui.dialog("markAllRead") },
                    { icon: "archive", text: qsTr("Archived"), run: () => Ui.push("archived") },
                    { icon: "list-hide", text: qsTr("Hide chat list"), run: () => Ui.showList(false) },
                    { separator: true },
                    { icon: "lock", text: qsTr("Lock WhatsLight"), run: () => Ui.settings.app_lock ? Core.send({ do: "lock" }) : Ui.dialog("code", { kind: "app_lock" }) },
                    { icon: "logout", text: qsTr("Log out"), danger: true, run: () => Ui.dialog("unlink") }
                ], this, width, height + 4)
            },
            IconButton {
                visible: page.kind === "channels"
                iconName: "add"
                hint: qsTr("Add channel")
                onClicked: Ui.menu([
                    { icon: "search", text: qsTr("Find channels"), run: () => Ui.push("findChannels") },
                    { icon: "link", text: qsTr("Open a channel by its link"), run: () => Ui.dialog("findChannel") },
                    { icon: "add", text: qsTr("Create channel"), run: () => Ui.dialog("newChannel") }
                ], this, width, height + 4)
            },
            IconButton {
                visible: page.kind === "locked"
                iconName: "more"
                hint: qsTr("Menu")
                onClicked: Ui.menu([
                    { icon: "key", text: qsTr("Change secret code"), run: () => Ui.dialog("code", { kind: "chat_lock" }) },
                    Ui.settings.locked_hidden ? { icon: "eye", text: qsTr("Show locked chats in the list"), run: () => Ui.set("locked_hidden", false) }
                                              : { icon: "eye-off", text: qsTr("Hide locked chats from the list"), run: () => { Ui.set("locked_hidden", true); Ui.toast(qsTr("Type your secret code into the search to find them")) } }
                ], this, width, height + 4)
            }
        ]
    }
    ChatPicker { anchors.fill: header; visible: Ui.picking }

    SearchField {
        id: search
        visible: page.kind === "chats" && !page.narrow
        anchors { top: header.bottom; left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 }
        placeholderText: qsTr("Search or start a new chat")
        onTextChanged: searchTimer.restart()
        // Escape leaves the search first and not the chat
        busy: page.searching || activeFocus && !!Ui.chat
        onCleared: {
            page.endSearch()
            focus = false
            if (Ui.chat)
                Ui.composerFocusRequested()
        }
        Keys.onDownPressed: page.step(1)
        Keys.onReturnPressed: {
            for (let i = 0; i < Core.chats.count; ++i) {
                if (Core.chats.at(i).kind !== "heading")
                    return page.open(Core.chats.at(i))
            }
            // Nothing found: it may be the code of the hidden chats
            if (Ui.settings.locked_hidden && text)
                Core.send({ do: "show_locked", code: text })
        }
        Timer { id: searchTimer; interval: 90; onTriggered: page.runSearch() }
    }
    Connections {
        target: Core
        enabled: page.kind === "chats"
        function onHappened(name, data) {
            if (name === "locked_open" && search.text) {
                page.endSearch()
                Ui.push("locked")
            }
        }
    }

    Flickable {
        id: chips
        visible: page.kind === "chats" && !page.narrow
        anchors { top: search.bottom; topMargin: visible ? 10 : 0; left: parent.left; right: parent.right }
        height: visible ? 32 : 0
        contentWidth: (page.searching ? kindRow.width : chipRow.width) + 40
        boundsBehavior: Flickable.StopAtBounds
        clip: true
        SmoothScroll { target: chips }
        Row {
            id: chipRow
            x: 20
            visible: !page.searching
            spacing: 8
            Repeater {
                model: [
                    { name: "all", text: qsTr("All"), count: 0 },
                    { name: "unread", text: qsTr("Unread"), count: page.counts ? page.counts.chats : 0 },
                    { name: "unanswered", text: qsTr("Unanswered"), count: page.counts ? page.counts.unanswered || 0 : 0 },
                    { name: "favorites", text: qsTr("Favorites"), count: page.counts ? page.counts.favorites : 0 },
                    { name: "groups", text: qsTr("Groups"), count: page.counts ? page.counts.groups : 0 }
                ]
                FilterChip {
                    id: chip
                    required property var modelData
                    text: modelData.text + (modelData.count ? " " + modelData.count : "")
                    chosen: page.filter === modelData.name
                    onClicked: Ui.set("filter", modelData.name)
                    onMenuRequested: modelData.name === "favorites" ? page.favoritesMenu(chip) : modelData.name === "unanswered" ? page.answeredMenu(chip) : undefined
                }
            }
            Repeater {
                model: page.lists
                FilterChip {
                    id: listChip
                    required property var modelData
                    readonly property int count: page.counts && page.counts.lists[modelData.id] || 0
                    text: modelData.name + (count ? " " + count : "")
                    chosen: page.filter === "list " + modelData.id
                    onClicked: Ui.set("filter", "list " + modelData.id)
                    onMenuRequested: page.listMenu(modelData, listChip)
                }
            }
            IconButton { width: 32; height: 32; iconName: "add"; iconSize: 20; tint: Theme.contentDim; hint: qsTr("New list"); onClicked: Ui.dialog("list") }
        }
        Row {
            id: kindRow
            x: 20
            visible: page.searching
            spacing: 8
            Repeater {
                model: [
                    { name: "image", text: qsTr("Photos") }, { name: "video", text: qsTr("Videos") }, { name: "link", text: qsTr("Links") },
                    { name: "gif", text: qsTr("GIFs") }, { name: "voice", text: qsTr("Voice messages") }, { name: "document", text: qsTr("Documents") },
                    { name: "audio", text: qsTr("Audio") }, { name: "poll", text: qsTr("Polls") }, { name: "event", text: qsTr("Events") }
                ]
                FilterChip {
                    required property var modelData
                    text: modelData.text
                    chosen: page.searchKind === modelData.name
                    onClicked: { page.searchKind = chosen ? "" : modelData.name; page.runSearch(); search.forceActiveFocus() }
                }
            }
        }
    }

    EdgeFade { row: chips }
    EdgeFade { row: chips; atStart: true }

    ConnectionNotice {
        id: notice
        visible: wanted && !page.narrow
        anchors { top: page.kind === "chats" ? chips.bottom : header.bottom; topMargin: wanted ? 10 : 0; left: parent.left; leftMargin: 20; right: parent.right; rightMargin: 20 }
        height: wanted ? implicitHeight : 0
    }

    UpdateNotice {
        id: update
        visible: wanted && !page.narrow && page.kind === "chats"
        anchors { top: notice.bottom; topMargin: visible ? 10 : 0; left: parent.left; leftMargin: 20; right: parent.right; rightMargin: 20 }
        height: visible ? implicitHeight : 0
    }

    component FolderRow: Item {
        id: folder
        property string iconName
        property string text
        property string count
        readonly property bool compact: !!Ui.settings && !!Ui.settings.compact_list
        signal clicked()
        width: parent ? parent.width : 0
        height: compact ? 40 : 48
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: clicked()
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle {
            anchors { fill: parent; leftMargin: 10; rightMargin: 10 }
            radius: 12
            color: folderHover.hovered || folder.activeFocus ? Theme.surfaceHighlight : "transparent"
        }
        // Below the pictures and the names of the chats
        Icon { x: folder.compact ? 29 : 34; anchors.verticalCenter: parent.verticalCenter; iconName: folder.iconName; size: folder.compact ? 20 : 21; color: Theme.link }
        Label { x: folder.compact ? 72 : 83; anchors.verticalCenter: parent.verticalCenter; text: folder.text; size: folder.compact ? 15 : 16 }
        Label { anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } text: folder.count; size: 12; strong: true; color: Theme.link }
        HoverHandler { id: folderHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: folder.clicked() }
    }
    Column {
        id: folders
        readonly property bool wanted: page.kind === "chats" && !page.searching && page.filter === "all" && !!page.counts && !Ui.picking && !page.narrow
        anchors { top: update.bottom; topMargin: 6; left: parent.left; right: parent.right }
        FolderRow {
            visible: folders.wanted && page.counts.lockedChats > 0 && !Ui.settings.locked_hidden
            iconName: "lock"
            text: qsTr("Locked chats")
            onClicked: page.showLocked()
        }
        FolderRow {
            visible: page.kind === "channels"
            iconName: "channels"
            text: qsTr("Find channels")
            onClicked: Ui.push("findChannels")
        }
        FolderRow {
            visible: folders.wanted && page.counts.archivedChats > 0
            iconName: "archive"
            text: qsTr("Archived")
            count: page.counts && page.counts.archived ? page.counts.archived : ""
            onClicked: Ui.push("archived")
        }
    }

    SmoothList {
        id: list
        anchors { top: page.narrow ? rail.bottom : folders.bottom; topMargin: page.narrow ? 8 : 2; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: Core.chats
        delegate: ChatRow {
            width: ListView.view.width
            narrow: page.narrow
            choosing: Ui.picking
            chosen: !!Ui.picked[row.id]
            onClicked: page.open(row)
        }
        move: Transition { NumberAnimation { property: "y"; duration: Theme.time(160); easing.type: Easing.OutCubic } }
        displaced: Transition { NumberAnimation { property: "y"; duration: Theme.time(160); easing.type: Easing.OutCubic } }

        EmptyNote {
            // Icon, title, text
            readonly property var words: search.text || page.searchKind ? ["search", qsTr("Nothing found"), qsTr("No chat, contact or message fits your search")]
                : page.kind === "archived" ? ["archive", qsTr("No archived chats"), qsTr("Archive a chat from its menu to take it out of the list")]
                : page.kind === "locked" ? ["lock", qsTr("No locked chats"), qsTr("Lock a chat from its menu to hide it behind a code")]
                : page.kind === "channels" ? ["channels", qsTr("No channels yet"), qsTr("Channels you follow appear here")]
                : page.filter === "unread" ? ["mail-read", qsTr("No unread chats"), qsTr("You have read everything")]
                : page.filter === "unanswered" ? ["check-circle", qsTr("Everything answered"), qsTr("Chats where somebody waits for your answer appear here")]
                : page.filter === "favorites" ? ["heart", qsTr("No favorites yet"), qsTr("Add people and groups to your favorites from their menu")]
                : page.filter === "groups" ? ["group", qsTr("No groups yet"), qsTr("Groups you are in appear here")]
                : page.filter !== "all" ? ["list", qsTr("No chats in this list"), qsTr("Add a chat to the list from its menu")]
                : Core.state.link && Core.state.link.syncing ? ["chats", qsTr("Your chats are on their way"), qsTr("Your phone is sending them, this can take a few minutes")]
                : ["chats", qsTr("No chats yet"), qsTr("Start one with the button at the top")]
            anchors.fill: parent
            visible: !Core.chats.count && !page.narrow
            iconName: words[0]
            title: words[1]
            text: words[2]
        }
    }
}
