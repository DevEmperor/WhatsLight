import QtQuick
import WhatsLight

// The left column: the page of the navigation bar with everything opened on top of it
Rectangle {
    id: sidebar

    color: Theme.surface
    clip: true

    // Somebody has hidden the list. Everything that needs room still gets it.
    property bool hidden: false
    readonly property bool narrow: hidden && !cover.active && !over.active && !Ui.picking && !chats.sought && !chats.searching

    function focusSearch() {
        Ui.go("chats")
        chats.focusSearch()
    }
    function step(by) { chats.step(by) }
    function openAt(number) { chats.openAt(number) }

    // The chats stay alive under every other page, so coming back is immediate
    ChatList {
        id: chats
        anchors.fill: parent
        narrow: sidebar.narrow
        visible: !cover.active && !over.active
    }

    Loader {
        id: cover
        anchors.fill: parent
        active: Ui.page !== "chats"
        visible: !over.active
        sourceComponent: {
            switch (Ui.page) {
            case "calls": return callsPage
            case "status": return statusPage
            case "channels": return channelsPage
            case "communities": return communitiesPage
            case "media": return libraryPage
            case "settings": return settingsPage
            case "profile": return profilePage
            }
            return null
        }
    }

    Loader {
        id: over
        anchors { top: parent.top; bottom: parent.bottom }
        width: parent.width
        active: Ui.top !== null
        sourceComponent: {
            if (!Ui.top)
                return null
            switch (Ui.top.page) {
            case "archived": return archivedPage
            case "locked": return lockedPage
            case "starred": return starredPage
            case "newChat": return newChatPage
            case "newGroup": return newGroupPage
            case "newContact": return newContactPage
            case "newCommunity": return newCommunityPage
            case "community": return communityPage
            case "findChannels": return findChannelsPage
            case "settings": return Ui.top.name === "large" ? largeFiles : settingsPart
            }
            return null
        }
        onLoaded: slide.restart()
        NumberAnimation { id: slide; target: over; property: "x"; from: -60; to: 0; duration: 140; easing.type: Easing.OutCubic }
    }

    Rectangle {
        anchors { right: parent.right; top: parent.top; bottom: parent.bottom }
        width: 1
        color: Theme.divider
    }

    Component { id: archivedPage; ChatList { kind: "archived" } }
    Component { id: lockedPage; ChatList { kind: "locked" } }
    Component { id: channelsPage; ChatList { kind: "channels" } }
    Component { id: callsPage; CallsPage {} }
    Component { id: statusPage; StatusPage {} }
    Component { id: communitiesPage; CommunitiesPage {} }
    Component { id: libraryPage; LibraryPage {} }
    Component { id: settingsPage; SettingsPage {} }
    Component { id: settingsPart; SettingsPart { name: Ui.top ? Ui.top.name || "" : ""; wanted: Ui.top ? Ui.top.row || "" : "" } }
    Component { id: largeFiles; LargeFiles {} }
    Component { id: profilePage; ProfilePage {} }
    Component { id: starredPage; StarredPage {} }
    Component { id: newChatPage; NewChatPage {} }
    Component { id: newGroupPage; NewGroupPage {} }
    Component { id: newContactPage; NewContactPage {} }
    Component { id: newCommunityPage; NewCommunityPage {} }
    Component { id: findChannelsPage; FindChannelsPage {} }
    Component { id: communityPage; CommunityPage { community: Ui.top ? Ui.top.id || "" : "" } }
}
