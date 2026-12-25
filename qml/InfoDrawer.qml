import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Contact info or group info
Item {
    id: drawer

    readonly property var info: Core.state.info || ({ id: "", title: "", members: [], common: [], media: [], docs: [], links: [] })
    property string page: "" // "", "media", "permissions" or "members"
    readonly property bool isPerson: !info.group && !info.channel

    component Gap: Rectangle { width: parent ? parent.width : 0; height: 10; color: Theme.dark ? "#101111" : Theme.surfaceEmphasized }

    function memberMenu(member, x, y, from) {
        const chat = info.id
        const change = kind => () => Core.send({ do: "member", chat: chat, member: member.id, change: kind })
        const entries = [{ icon: "chats", text: qsTr("Message %1").arg(member.name.replace(/^~/, "")), run: () => Ui.openChat(member.id) },
                         { icon: "info", text: qsTr("View contact"), run: () => Ui.showInfo(member.id) }]
        if (member.changes.includes("promote"))
            entries.push({ icon: "shield", text: qsTr("Make group admin"), run: change("promote") })
        if (member.changes.includes("demote"))
            entries.push({ icon: "shield", text: qsTr("Dismiss as admin"), run: change("demote") })
        if (member.changes.includes("remove"))
            entries.push({ icon: "person-remove", text: qsTr("Remove"), danger: true, run: () => Ui.dialog("removeMember", { chat: chat, member: member.id, name: member.name, title: info.title }) })
        if (!member.me)
            Ui.menu(entries, from, x, y)
    }

    DrawerHeader {
        id: header
        title: drawer.page === "media" ? qsTr("Media, links and docs") : drawer.page === "permissions" ? qsTr("Group permissions")
               : drawer.page === "members" ? qsTr("Members") : drawer.info.group ? qsTr("Group info") : drawer.info.channel ? qsTr("Channel info") : qsTr("Contact info")
        back: drawer.page !== ""
        onClosed: drawer.page ? drawer.page = "" : Ui.closeDrawer()
    }

    SharedMedia {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: drawer.page === "media"
        info: drawer.info
    }

    Column {
        anchors { top: header.bottom; left: parent.left; right: parent.right }
        visible: drawer.page === "permissions"
        readonly property var rights: drawer.info.permissions || ({})
        function set(name, on) { Core.send({ do: "group_permission", chat: drawer.info.id, permission: name, members: on }) }
        Label { x: 26; topPadding: 16; bottomPadding: 6; text: qsTr("Members can"); size: 14; strong: true; color: Theme.link }
        SettingRow { title: qsTr("Edit group settings"); text: qsTr("Name, icon, description, disappearing messages and pinned messages"); toggles: true; on: !!parent.rights.info; onClicked: parent.set("info", !on) }
        SettingRow { title: qsTr("Send new messages"); toggles: true; on: !!parent.rights.send; onClicked: parent.set("send", !on) }
        SettingRow { title: qsTr("Add other members"); toggles: true; on: !!parent.rights.add; onClicked: parent.set("add", !on) }
        Label { x: 26; topPadding: 16; bottomPadding: 6; text: qsTr("Admins can"); size: 14; strong: true; color: Theme.link }
        SettingRow { title: qsTr("Approve new members"); text: qsTr("Admins have to approve everyone who wants to join"); toggles: true; on: !!parent.rights.approve; onClicked: parent.set("approve", !on) }
    }

    Item {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: drawer.page === "members"
        SearchField { id: memberSearch; anchors { left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 } placeholderText: qsTr("Search members") }
        SmoothList {
            anchors { top: memberSearch.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
            model: drawer.page === "members" ? drawer.info.members.filter(member => member.name.toLowerCase().includes(memberSearch.text.toLowerCase())) : []
            delegate: PersonRow {
                required property var modelData
                width: ListView.view.width
                person: modelData.id
                title: modelData.name
                text: modelData.text || ""
                note: modelData.admin ? qsTr("Group admin") : ""
                onClicked: drawer.memberMenu(modelData, 120, 40, this)
                onMenuWanted: (x, y, from) => drawer.memberMenu(modelData, x, y, from)
            }
        }
    }

    Flickable {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: !drawer.page
        contentHeight: column.height + 30
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        Controls.ScrollBar.vertical: ThinScrollBar {}

        Column {
            id: column
            width: parent.width

            Item {
                width: parent.width
                height: 262
                Item {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 18
                    width: 130
                    height: 130
                    Avatar { size: 130; person: drawer.info.id || ""; group: !!drawer.info.group; symbol: drawer.info.channel ? "channels" : group ? "group-filled" : "person-filled" }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler {
                        onTapped: {
                            const id = drawer.info.id
                            const view = () => { Ui.personRequested(id, drawer.info.title) }
                            if (!drawer.info.group || !drawer.info.canEdit)
                                return view()
                            Ui.menu([
                                { icon: "eye", text: qsTr("View photo"), run: view },
                                { icon: "image", text: qsTr("Change photo"), run: () => Core.send({ do: "group_picture", chat: id }) },
                                { icon: "delete", text: qsTr("Remove photo"), danger: true, run: () => Core.send({ do: "group_picture", chat: id, remove: true }) }
                            ], parent, 100, 100)
                        }
                    }
                }
                Label { anchors.horizontalCenter: parent.horizontalCenter; y: 160; width: Math.min(implicitWidth, parent.width - 40); text: drawer.info.title || ""; size: 22 }
                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 192
                    text: drawer.info.group ? qsTr("Group · %1 members").arg(drawer.info.count || 0) : drawer.info.phone || ""
                    size: 15
                    dim: true
                }
                Label { anchors.horizontalCenter: parent.horizontalCenter; y: 216; visible: !!drawer.info.pushName && drawer.info.pushName !== drawer.info.title; text: "~" + (drawer.info.pushName || ""); size: 14; dim: true }
            }
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                spacing: 10
                bottomPadding: 18
                component Action: Rectangle {
                    id: action
                    property string iconName
                    property string text
                    signal clicked()
                    width: 92
                    height: 62
                    radius: 14
                    color: actionHover.hovered ? Theme.surfaceHighlight : "transparent"
                    border { width: 1; color: Theme.divider }
                    Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 9; iconName: action.iconName; size: 23; color: Theme.link }
                    Label { anchors.horizontalCenter: parent.horizontalCenter; y: 36; text: action.text; size: 13 }
                    HoverHandler { id: actionHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: action.clicked() }
                }
                Action { visible: drawer.isPerson && !drawer.info.me; iconName: "call"; text: qsTr("Voice"); onClicked: Core.send({ do: "call", chat: drawer.info.id, video: false }) }
                Action { visible: drawer.isPerson && !drawer.info.me; iconName: "video"; text: qsTr("Video"); onClicked: Core.send({ do: "call", chat: drawer.info.id, video: true }) }
                Action { visible: !!drawer.info.canAdd; iconName: "person-add"; text: qsTr("Add"); onClicked: Ui.dialog("addMembers", { chat: drawer.info.id, members: drawer.info.members.map(member => member.id) }) }
                Action {
                    iconName: Ui.chat && Ui.chat.id === drawer.info.id ? "search" : "chats"
                    text: Ui.chat && Ui.chat.id === drawer.info.id ? qsTr("Search") : qsTr("Message")
                    onClicked: Ui.chat && Ui.chat.id === drawer.info.id ? (Core.send({ do: "close_info" }), Ui.drawer = "search") : Ui.openChat(drawer.info.id)
                }
            }

            Gap { visible: about.visible || editName.visible }
            EditableLine { id: editName; visible: !!drawer.info.group && !!drawer.info.canEdit; title: qsTr("Group subject"); text: drawer.info.title || ""; onSaved: text => Core.send({ do: "group_name", chat: drawer.info.id, name: text }) }
            EditableLine {
                id: about
                visible: (!!drawer.info.descriptionText || (!!drawer.info.group && !!drawer.info.canEdit)) && !drawer.isPerson
                title: qsTr("Description")
                text: drawer.info.descriptionText || ""
                most: 2048
                editable: !!drawer.info.canEdit
                onSaved: text => Core.send({ do: "group_description", chat: drawer.info.id, text: text })
            }

            Gap {}
            SettingRow {
                iconName: "image"
                title: qsTr("Media, links and docs")
                value: (drawer.info.media.length + drawer.info.docs.length + drawer.info.links.length) || ""
                arrow: true
                onClicked: drawer.page = "media"
            }
            Row {
                x: 26
                height: visible ? 100 : 0
                visible: drawer.info.media.length > 0
                spacing: 8
                Repeater {
                    model: drawer.info.media.slice(0, Math.floor((drawer.width - 44) / 98))
                    MediaTile { required property var modelData; item: modelData; width: 90; height: 90 }
                }
            }
            SettingRow { iconName: "star"; title: qsTr("Starred messages"); value: drawer.info.starred || ""; arrow: true; onClicked: Ui.push("starred") }

            Gap {}
            SettingRow {
                iconName: "mute"
                title: qsTr("Mute notifications")
                toggles: true
                on: !!drawer.info.muted
                onClicked: on ? Core.send({ do: "mute", chat: drawer.info.id }) : Ui.dialog("mute", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow {
                visible: !drawer.info.channel
                iconName: "timer"
                title: qsTr("Disappearing messages")
                text: drawer.info.disappearing || qsTr("Off")
                arrow: true
                onClicked: Ui.dialog("disappearing", { chat: drawer.info.id, seconds: drawer.info.disappearingSeconds || 0 })
            }
            SettingRow { visible: !!drawer.info.group && !!drawer.info.admin; iconName: "settings"; title: qsTr("Group permissions"); arrow: true; onClicked: drawer.page = "permissions" }
            SettingRow { iconName: "lock"; title: qsTr("Encryption"); text: qsTr("Messages and calls are end-to-end encrypted"); available: true }

            Gap { visible: drawer.info.common.length > 0 }
            Label { x: 26; topPadding: 14; bottomPadding: 4; visible: drawer.info.common.length > 0; text: drawer.info.common.length === 1 ? qsTr("1 group in common") : qsTr("%1 groups in common").arg(drawer.info.common.length); size: 14; dim: true }
            Repeater {
                model: drawer.info.common
                PersonRow { required property var modelData; width: column.width; person: modelData.id; group: true; title: modelData.name; text: modelData.text; onClicked: Ui.openChat(modelData.id) }
            }

            Gap { visible: !!drawer.info.group }
            Item {
                width: parent.width
                height: 48
                visible: !!drawer.info.group
                Label { x: 26; anchors.verticalCenter: parent.verticalCenter; text: qsTr("%1 members").arg(drawer.info.count || 0); size: 14; dim: true }
                IconButton { anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter } iconName: "search"; iconSize: 20; tint: Theme.contentDim; hint: qsTr("Search members"); onClicked: drawer.page = "members" }
            }
            PersonRow { visible: !!drawer.info.canAdd; width: parent.width; iconName: "person-add"; title: qsTr("Add member"); onClicked: Ui.dialog("addMembers", { chat: drawer.info.id, members: drawer.info.members.map(member => member.id) }) }
            PersonRow { visible: !!drawer.info.canShare; width: parent.width; iconName: "link"; title: qsTr("Invite to group via link"); onClicked: { Core.send({ do: "invite_link", chat: drawer.info.id }); Ui.dialog("inviteLink", { chat: drawer.info.id }) } }
            Repeater {
                model: drawer.info.members.slice(0, 10)
                PersonRow {
                    required property var modelData
                    width: column.width
                    person: modelData.id
                    title: modelData.name
                    text: modelData.text || ""
                    note: modelData.admin ? qsTr("Group admin") : ""
                    onClicked: drawer.memberMenu(modelData, 120, 40, this)
                    onMenuWanted: (x, y, from) => drawer.memberMenu(modelData, x, y, from)
                }
            }
            PushButton { x: 12; visible: drawer.info.members.length > 10; flat: true; text: qsTr("View all (%1 more)").arg(drawer.info.members.length - 10); onClicked: drawer.page = "members" }

            Gap {}
            SettingRow {
                visible: !drawer.info.channel
                iconName: drawer.info.favorite ? "heart-filled" : "heart"
                title: drawer.info.favorite ? qsTr("Remove from favorites") : qsTr("Add to favorites")
                onClicked: Core.send({ do: "favorite", chat: drawer.info.id, on: !drawer.info.favorite })
            }
            SettingRow {
                visible: drawer.isPerson && !drawer.info.me
                iconName: "edit"
                title: drawer.info.name ? qsTr("Edit contact") : qsTr("Save contact")
                onClicked: Ui.dialog("saveContact", { id: drawer.info.id, name: drawer.info.name || drawer.info.pushName || "", phone: drawer.info.phone })
            }
            SettingRow {
                visible: drawer.isPerson && !drawer.info.me && !!drawer.info.name
                iconName: "person-remove"
                title: qsTr("Delete contact")
                onClicked: Ui.dialog("forgetContact", { id: drawer.info.id, title: drawer.info.title })
            }
            SettingRow { iconName: "clear-chat"; title: qsTr("Clear chat"); danger: true; onClicked: Ui.dialog("clear", { chat: drawer.info.id, title: drawer.info.title, group: drawer.info.group }) }
            SettingRow {
                visible: drawer.isPerson && !drawer.info.me
                iconName: "block"
                danger: true
                title: drawer.info.blocked ? qsTr("Unblock %1").arg(drawer.info.title) : qsTr("Block %1").arg(drawer.info.title)
                onClicked: drawer.info.blocked ? Core.send({ do: "block", chat: drawer.info.id, on: false }) : Ui.dialog("block", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow { visible: !!drawer.info.leavable; iconName: "logout"; danger: true; title: drawer.info.channel ? qsTr("Unfollow") : qsTr("Exit group"); onClicked: Ui.dialog("leave", { chat: drawer.info.id, title: drawer.info.title, channel: drawer.info.channel }) }
            SettingRow { visible: !drawer.info.leavable; iconName: "delete"; danger: true; title: drawer.info.group ? qsTr("Delete group") : qsTr("Delete chat"); onClicked: Ui.dialog("deleteChat", { chat: drawer.info.id, title: drawer.info.title, group: drawer.info.group }) }
        }
    }
}
