import QtQuick
import QtQuick.Controls.Basic as Controls
import QtQuick.Dialogs
import WhatsLight

// Contact info or group info
Item {
    id: drawer

    property var info: ({ id: "", title: "", members: [], common: [], media: [], docs: [], links: [] })
    // When it closes the core forgets it at once, but it is still to be seen for a moment
    readonly property var told: Core.state.info || null
    onToldChanged: if (told) info = told
    property string page: "" // "", "media", "starred", "permissions", "members", "past" or "requests"
    onPageChanged: turned.restart()
    transform: turned.shift
    Entrance { id: turned; item: drawer; fromX: drawer.page ? 30 : -30 }
    readonly property bool isPerson: !info.group && !info.channel
    readonly property bool known: Core.chats.find(info.id) >= 0 || (!!Ui.chat && Ui.chat.id === info.id)
    readonly property var channel: info.channel ? info.channelInfo || null : null
    // Only WhatsApp's people of a channel get to know them
    readonly property var followers: channel && channel.people || []
    readonly property bool runs: !!channel && (channel.role === "owner" || channel.role === "admin")
    readonly property var exporting: Ui.more.exporting && Ui.more.exporting.id === info.id ? Ui.more.exporting : null

    FileDialog {
        id: channelPicture
        parentWindow: Ui.window
        title: qsTr("Channel photo")
        nameFilters: [qsTr("Photos (%1)").arg("*.jpg *.jpeg *.png *.webp *.bmp")]
        onAccepted: Core.send({ do: "channel_picture", chat: drawer.info.id, path: Desktop.localFiles([selectedFile])[0] })
    }

    FolderDialog {
        id: chatFolder
        parentWindow: Ui.window
        onAccepted: drawer.setFor("folders", Desktop.localPath(selectedFolder) || null)
    }
    // A setting of this chat alone, null follows the others again
    function setFor(key, value) { Core.send({ do: "set_for", key: key, chat: info.id, value: value }) }

    // The page belongs to the person or group it was opened for
    readonly property string shownId: info.id || ""
    onShownIdChanged: {
        page = ""
        scroller.contentY = 0
        portraits = []
        if (shownId && !info.channel)
            Core.send({ do: "portraits", person: shownId })
    }
    // What was their picture before, the latest first
    property var portraits: []
    Connections {
        target: Core
        function onHappened(name, data) {
            if (name === "portraits" && data.person === drawer.shownId)
                drawer.portraits = data.list
        }
    }

    component Gap: Rectangle { width: parent ? parent.width : 0; height: 10; color: Theme.gap }

    // Tag and number of a member in one line
    function memberText(member) { return [member.tag, member.text].filter(part => part).join(" · ") }
    function editTag() {
        const chat = info.id
        Ui.dialog("input", {
            title: qsTr("Member tag"), text: info.myTag || "", hint: qsTr("For example Goalkeeper or Anna's father"), empty: true, most: 30,
            note: qsTr("Everyone in this group sees your tag next to your name"),
            run: text => Core.send({ do: "member_tag", chat: chat, text: text.trim() })
        })
    }
    function memberMenu(member, x, y, from) {
        const chat = info.id
        if (member.me)
            return Ui.menu([{ icon: "tag", text: member.tag ? qsTr("Change member tag") : qsTr("Add member tag"), run: editTag }], from, x, y)
        const change = kind => () => Core.send({ do: "member", chat: chat, member: member.id, change: kind })
        const entries = [{ icon: "chats", text: qsTr("Message %1").arg(member.name.replace(/^~/, "")), run: () => Ui.openChat(member.id) },
                         { icon: "info", text: qsTr("View contact"), run: () => Ui.showInfo(member.id) }]
        if (member.changes.includes("promote"))
            entries.push({ icon: "shield", text: qsTr("Make group admin"), run: change("promote") })
        if (member.changes.includes("demote"))
            entries.push({ icon: "shield", text: qsTr("Dismiss as admin"), run: change("demote") })
        if (member.changes.includes("remove"))
            entries.push({ icon: "person-remove", text: qsTr("Remove"), danger: true, run: () => Ui.dialog("removeMember", { chat: chat, member: member.id, name: member.name, title: info.title }) })
        Ui.menu(entries, from, x, y)
    }
    function addMembers() {
        const rights = info.permissions || {}
        Ui.dialog("addMembers", { chat: info.id, members: info.members.map(member => member.id), history: info.admin || !!rights.history })
    }
    function answerRequest(people, accept) {
        Core.send({ do: "answer_join_request", chat: info.id, people: people, accept: accept })
        if (people.length === info.requests.length)
            page = ""
    }

    DrawerHeader {
        id: header
        title: drawer.page === "media" ? qsTr("Media, links and docs") : drawer.page === "starred" ? qsTr("Starred messages") : drawer.page === "permissions" ? qsTr("Group permissions")
               : drawer.page === "members" ? qsTr("Members") : drawer.page === "past" ? qsTr("Past members") : drawer.page === "requests" ? qsTr("Requests to join")
               : drawer.info.group ? qsTr("Group info") : drawer.info.channel ? qsTr("Channel info") : qsTr("Contact info")
        back: drawer.page !== ""
        onClosed: drawer.page ? drawer.page = "" : Ui.closeDrawer()
    }

    // Only there while somebody looks at it, so the drawer opens without waiting for all of them
    component Page: Loader {
        property string name
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        active: drawer.page === name
    }

    Page { name: "media"; sourceComponent: SharedMedia { info: drawer.info } }

    Page { name: "starred"; sourceComponent: Item {
        SmoothList {
            anchors.fill: parent
            visible: count > 0
            model: Core.chatStarred
            delegate: StarredRow { width: ListView.view.width; chat: drawer.info.id }
        }
        EmptyNote {
            anchors.fill: parent
            visible: !Core.chatStarred.count
            iconName: "star"
            title: qsTr("No starred messages")
            text: qsTr("Star a message in its menu to find it again here")
        }
    } }

    Page { name: "permissions"; sourceComponent: Column {
        readonly property var rights: drawer.info.permissions || ({})
        function set(name, on) { Core.send({ do: "group_permission", chat: drawer.info.id, permission: name, members: on }) }
        SettingTitle { text: qsTr("Members can") }
        SettingRow { iconName: "edit"; title: qsTr("Edit group settings"); text: qsTr("Name, icon, description, disappearing messages and pinned messages"); toggles: true; on: !!parent.rights.info; onClicked: parent.set("info", !on) }
        SettingRow { iconName: "chats"; title: qsTr("Send new messages"); toggles: true; on: !!parent.rights.send; onClicked: parent.set("send", !on) }
        SettingRow { iconName: "group-add"; title: qsTr("Add other members"); toggles: true; on: !!parent.rights.add; onClicked: parent.set("add", !on) }
        SettingRow { iconName: "link"; title: qsTr("Invite via link"); text: qsTr("Members can see and share the invite link"); toggles: true; on: !!parent.rights.link; onClicked: Core.send({ do: "member_right", chat: drawer.info.id, right: "link", members: !on }) }
        SettingRow { iconName: "history"; title: qsTr("Send message history to new members"); toggles: true; on: !!parent.rights.history; onClicked: Core.send({ do: "member_right", chat: drawer.info.id, right: "history", members: !on }) }
        SettingTitle { text: qsTr("Admins can") }
        SettingRow { iconName: "check-circle"; title: qsTr("Approve new members"); text: qsTr("Admins have to approve everyone who wants to join"); toggles: true; on: !!parent.rights.approve; onClicked: parent.set("approve", !on) }
    } }

    Page { name: "members"; sourceComponent: Item {
        SearchField { id: memberSearch; anchors { left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 } placeholderText: qsTr("Search members") }
        SmoothList {
            anchors { top: memberSearch.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
            model: drawer.info.members.filter(member => member.name.toLowerCase().includes(memberSearch.text.toLowerCase()))
            delegate: PersonRow {
                required property var modelData
                width: ListView.view.width
                person: modelData.id
                title: modelData.name
                text: drawer.memberText(modelData)
                note: modelData.admin ? qsTr("Group admin") : ""
                onClicked: drawer.memberMenu(modelData, 120, 40, this)
                onMenuWanted: (x, y, from) => drawer.memberMenu(modelData, x, y, from)
            }
        }
    } }

    Page { name: "past"; sourceComponent: Item {
        Label { id: pastNote; x: 26; width: parent.width - 52; topPadding: 12; bottomPadding: 10; text: qsTr("People who left or were removed in the last 60 days"); size: 14; dim: true; wrapMode: Text.Wrap }
        SmoothList {
            anchors { top: pastNote.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
            model: drawer.info.past
            delegate: PersonRow {
                required property var modelData
                width: ListView.view.width
                person: modelData.id
                title: modelData.name
                text: modelData.text
                onClicked: Ui.showInfo(modelData.id)
            }
        }
    } }

    Page { name: "requests"; sourceComponent: Item {
        SmoothList {
            anchors { top: parent.top; left: parent.left; right: parent.right; bottom: allRow.top }
            model: drawer.info.requests
            delegate: PersonRow {
                id: asking
                required property var modelData
                width: ListView.view.width
                person: modelData.id
                title: modelData.name
                text: modelData.text
                onClicked: Ui.showInfo(modelData.id)
                Row {
                    anchors { right: parent.right; rightMargin: 20; verticalCenter: parent.verticalCenter }
                    spacing: 6
                    IconButton { iconName: "close"; tint: Theme.negative; hint: qsTr("Reject %1").arg(asking.title); onClicked: drawer.answerRequest([asking.modelData.id], false) }
                    IconButton { iconName: "check"; tint: Theme.link; hint: qsTr("Accept %1").arg(asking.title); onClicked: drawer.answerRequest([asking.modelData.id], true) }
                }
            }
        }
        Row {
            id: allRow
            readonly property var everyone: (drawer.info.requests || []).map(person => person.id)
            anchors { bottom: parent.bottom; bottomMargin: 20; horizontalCenter: parent.horizontalCenter }
            height: visible ? 44 : 0
            visible: everyone.length > 1
            spacing: 10
            PushButton { outlined: true; danger: true; text: qsTr("Reject all"); onClicked: drawer.answerRequest(allRow.everyone, false) }
            PushButton { text: qsTr("Accept all"); onClicked: drawer.answerRequest(allRow.everyone, true) }
        }
    } }

    SmoothPage {
        id: scroller
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: !drawer.page
        contentHeight: column.height + 30

        Column {
            id: column
            width: parent.width

            Item {
                width: parent.width
                height: moreNames.text ? 262 : 238
                Item {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 18
                    width: 130
                    height: 130
                    Avatar { size: 130; person: drawer.info.id || ""; group: !!drawer.info.group; symbol: drawer.info.channel ? "channels" : group ? "group-filled" : "person-filled" }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: parent.choose() }
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Photo")
                    Accessible.onPressAction: choose()
                    Keys.onReturnPressed: choose()
                    Keys.onSpacePressed: choose()
                    Rectangle { anchors { fill: parent; margins: -4 } radius: width / 2; color: "transparent"; border { width: parent.activeFocus ? 2 : 0; color: Theme.accent } }

                    function choose() {
                        const id = drawer.info.id
                        const view = () => { Ui.personRequested(id, drawer.info.title) }
                        const own = drawer.runs
                        if (!own && (!drawer.info.group || !drawer.info.canEdit))
                            return view()
                        Ui.menu([
                            { icon: "eye", text: qsTr("View photo"), run: view },
                            { icon: "image", text: qsTr("Change photo"), run: () => own ? channelPicture.open() : Core.send({ do: "group_picture", chat: id }) },
                            { icon: "emoji", text: qsTr("Use an emoji"), run: () => Ui.dialog("emojiPicture", { run: path => Core.send(own ? { do: "channel_picture", chat: id, path: path } : { do: "group_picture", chat: id, path: path }) }) },
                            { icon: "delete", text: qsTr("Remove photo"), danger: true, run: () => Core.send(own ? { do: "channel_picture", chat: id } : { do: "group_picture", chat: id, remove: true }) }
                        ], this, 100, 100)
                    }
                }
                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 160
                    spacing: 6
                    Label { width: Math.min(implicitWidth, drawer.width - 70); text: drawer.info.title || ""; size: 22 }
                    Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!drawer.channel && !!drawer.channel.verified; iconName: "verified"; size: 19; color: Theme.accent }
                }
                Label {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 192
                    text: drawer.info.group ? (drawer.info.community ? qsTr("Group in %1 · %2 members").arg(drawer.info.community) : qsTr("Group · %1 members")).arg(drawer.info.count || 0)
                          : drawer.info.channel ? (!drawer.channel ? qsTr("Channel") : drawer.channel.count === "1" ? qsTr("Channel · 1 follower") : qsTr("Channel · %1 followers").arg(drawer.channel.count)) : drawer.info.phone || ""
                    size: 15
                    dim: true
                }
                Label {
                    id: moreNames
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 216
                    text: [drawer.info.username ? "@" + drawer.info.username : "",
                           drawer.isPerson && drawer.info.pushName && drawer.info.pushName !== drawer.info.title ? "~" + drawer.info.pushName : ""].filter(part => part).join(" · ")
                    size: 14
                    dim: true
                }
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
                    activeFocusOnTab: true
                    Accessible.role: Accessible.Button
                    Accessible.name: text
                    Accessible.onPressAction: clicked()
                    Keys.onReturnPressed: clicked()
                    Keys.onSpacePressed: clicked()
                    color: actionHover.hovered || activeFocus ? Theme.surfaceHighlight : "transparent"
                    border { width: 1; color: Theme.divider }
                    Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 9; iconName: action.iconName; size: 23; color: Theme.link }
                    Label { anchors.horizontalCenter: parent.horizontalCenter; y: 36; text: action.text; size: 13 }
                    HoverHandler { id: actionHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: action.clicked() }
                }
                Action { visible: drawer.isPerson && !drawer.info.me; iconName: "call"; text: qsTr("Voice"); onClicked: Core.send({ do: "call", chat: drawer.info.id, video: false }) }
                Action { visible: drawer.isPerson && !drawer.info.me; iconName: "video"; text: qsTr("Video"); onClicked: Core.send({ do: "call", chat: drawer.info.id, video: true }) }
                Action { visible: !!drawer.info.canAdd; iconName: "person-add"; text: qsTr("Add"); onClicked: drawer.addMembers() }
                Action {
                    iconName: Ui.chat && Ui.chat.id === drawer.info.id ? "search" : "chats"
                    text: Ui.chat && Ui.chat.id === drawer.info.id ? qsTr("Search") : qsTr("Message")
                    onClicked: Ui.chat && Ui.chat.id === drawer.info.id ? (Core.send({ do: "close_info" }), Ui.drawer = "search") : Ui.openChat(drawer.info.id)
                }
            }

            BusinessInfo { width: parent.width; business: drawer.info.business || null }

            Gap { visible: aboutText.visible }
            Item {
                width: parent.width
                height: aboutText.implicitHeight + 44
                visible: !!drawer.info.about || drawer.isPerson && !drawer.info.me
                Label { x: 26; y: 12; text: qsTr("About"); size: 13; dim: true }
                Paragraph { id: aboutText; x: 26; y: 32; width: parent.width - 52; text: drawer.info.about || qsTr("Not set or not shared with you"); size: 15.5; dim: !drawer.info.about }
            }

            Gap { visible: about.visible || editName.visible || !!drawer.channel }
            EditableLine { visible: drawer.runs; title: qsTr("Channel name"); text: drawer.info.title || ""; onSaved: text => Core.send({ do: "edit_channel", chat: drawer.info.id, name: text, text: drawer.channel.text || "" }) }
            EditableLine {
                visible: !!drawer.channel && (drawer.runs || !!drawer.channel.text)
                title: qsTr("Description")
                text: drawer.channel ? drawer.channel.text || "" : ""
                most: 2048
                long: true
                editable: drawer.runs
                onSaved: text => Core.send({ do: "edit_channel", chat: drawer.info.id, name: drawer.info.title, text: text })
            }
            SettingRow {
                visible: !!drawer.channel && !!drawer.channel.link
                iconName: "link"
                title: qsTr("Copy channel link")
                text: drawer.channel ? drawer.channel.link || "" : ""
                onClicked: { Desktop.copy(drawer.channel.link); Ui.toast(qsTr("Link copied")) }
            }
            ChannelInsights { width: parent.width; known: drawer.runs && drawer.channel.insights || null }
            SettingTitle { visible: drawer.followers.length > 0; text: qsTr("Followers") }
            SettingRow {
                visible: drawer.runs && drawer.channel.role === "owner"
                iconName: "person-add"
                title: qsTr("Invite admins")
                text: qsTr("They can post and change name, photo and description")
                onClicked: Ui.dialog("inviteAdmins", { chat: drawer.info.id, title: drawer.info.title, admins: drawer.followers.filter(person => person.role).map(person => person.id) })
            }
            Repeater {
                model: drawer.followers
                PersonRow {
                    required property var modelData
                    readonly property bool dismissable: modelData.role === "Admin" && drawer.channel.role === "owner"
                    width: parent.width
                    person: modelData.id
                    title: modelData.name
                    text: modelData.text || ""
                    note: modelData.role
                    onClicked: if (modelData.name !== qsTr("You")) Ui.openChat(modelData.id)
                    onMenuWanted: (x, y, from) => {
                        const id = drawer.info.id
                        if (dismissable)
                            Ui.menu([{ icon: "person-remove", text: qsTr("Dismiss as admin"), danger: true, run: () => Core.send({ do: "dismiss_channel_admin", chat: id, person: modelData.id }) }], from, x, y)
                    }
                }
            }
            EditableLine { id: editName; visible: !!drawer.info.group && !!drawer.info.canEdit; title: qsTr("Group subject"); text: drawer.info.title || ""; onSaved: text => Core.send({ do: "group_name", chat: drawer.info.id, name: text }) }
            EditableLine {
                id: about
                visible: (!!drawer.info.descriptionText || (!!drawer.info.group && !!drawer.info.canEdit)) && !drawer.isPerson
                title: qsTr("Description")
                text: drawer.info.descriptionText || ""
                most: 2048
                long: true
                editable: !!drawer.info.canEdit
                onSaved: text => Core.send({ do: "group_description", chat: drawer.info.id, text: text })
            }
            Label { x: 26; bottomPadding: 14; visible: text; text: drawer.info.created || (drawer.channel && drawer.channel.created ? qsTr("Created on %1").arg(drawer.channel.created) : ""); size: 13; dim: true }

            Gap { visible: drawer.portraits.length > 0 }
            Item {
                width: parent.width
                height: 120
                visible: drawer.portraits.length > 0
                Label { x: 26; y: 12; text: qsTr("Earlier photos"); size: 13; dim: true }
                ListView {
                    id: before
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 14 }
                    height: 68
                    orientation: ListView.Horizontal
                    spacing: 12
                    leftMargin: 26
                    rightMargin: 26
                    boundsBehavior: Flickable.StopAtBounds
                    SmoothScroll { target: before }
                    model: drawer.portraits
                    delegate: Item {
                        id: earlier
                        required property var modelData
                        required property int index
                        width: 68
                        height: 68
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Earlier photo, %1").arg(modelData.time)
                        Accessible.onPressAction: open()
                        Keys.onReturnPressed: open()
                        Keys.onSpacePressed: open()
                        // The hint does not stay on top of the viewer
                        property bool hinted: true
                        function open() { hinted = false; Ui.portraitsRequested(drawer.info.id, drawer.info.title, drawer.portraits, index) }
                        Image {
                            anchors.fill: parent
                            source: Pictures.preview(earlier.modelData.thumbnail, -1)
                            sourceSize: Qt.size(Math.round(width * Screen.devicePixelRatio), Math.round(height * Screen.devicePixelRatio))
                            asynchronous: true
                        }
                        Rectangle { anchors { fill: parent; margins: -3 } radius: width / 2; color: "transparent"; border { width: earlier.activeFocus ? 2 : 0; color: Theme.accent } }
                        Hint { text: earlier.modelData.time; shown: over.hovered && earlier.hinted; x: (parent.width - width) / 2; y: -height - 4 }
                        HoverHandler { id: over; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (!hovered) earlier.hinted = true }
                        TapHandler { onTapped: earlier.open() }
                        TapHandler {
                            acceptedButtons: Qt.RightButton
                            onTapped: point => {
                                const id = earlier.modelData.portrait
                                Ui.menu([{ icon: "delete", text: qsTr("Delete"), danger: true, run: () => Core.send({ do: "delete_portrait", id: id }) }], earlier, point.position.x, point.position.y)
                            }
                        }
                    }
                }
            }

            Gap {}
            SettingRow {
                iconName: "image"
                title: qsTr("Media, links and docs")
                value: (drawer.info.media.length + drawer.info.docs.length + drawer.info.links.length) || ""
                arrow: true
                onClicked: drawer.page = "media"
            }
            // The newest ones, from one edge to the other
            Row {
                id: newest
                readonly property int fit: Math.max(1, Math.floor((width + spacing) / 98))
                readonly property real tile: Math.floor((width - (fit - 1) * spacing) / fit)
                x: 26
                width: parent.width - 52
                height: tile + topPadding + bottomPadding
                visible: drawer.info.media.length > 0
                spacing: 8
                topPadding: 8
                bottomPadding: 14
                Repeater {
                    model: drawer.info.media.slice(0, newest.fit)
                    MediaTile { required property var modelData; item: modelData; width: newest.tile; height: newest.tile }
                }
            }
            SettingRow { iconName: "star"; title: qsTr("Starred messages"); value: drawer.info.starred || ""; arrow: true; onClicked: { Core.send({ do: "starred_in", chat: drawer.info.id }); drawer.page = "starred" } }
            SettingRow { iconName: "storage"; title: qsTr("Files on this computer"); arrow: true; onClicked: Ui.dialog("chatFiles", { chat: drawer.info.id, title: drawer.info.title }) }
            SettingRow {
                iconName: "folder"
                title: qsTr("Folder for saved files")
                text: drawer.info.folder || qsTr("The same as for all chats")
                arrow: true
                onClicked: drawer.info.folder ? Ui.menu([
                    { icon: "folder", text: qsTr("Choose another folder"), run: () => chatFolder.open() },
                    { icon: "close", text: qsTr("Same as for all chats"), run: () => drawer.setFor("folders", null) }
                ], this, 60, 40) : chatFolder.open()
            }
            SettingRow {
                visible: !drawer.info.channel
                iconName: "mic"
                title: qsTr("Speed of voice messages")
                text: drawer.info.voiceSpeed ? drawer.info.voiceSpeed + "×" : qsTr("The same as for all chats")
                arrow: true
                onClicked: Ui.dialog("choose", {
                    title: title, chosen: String(drawer.info.voiceSpeed || ""),
                    choices: [{ key: "", label: qsTr("The same as for all chats") }].concat([1, 1.25, 1.5, 1.75, 2].map(speed => ({ key: String(speed), label: speed + "×" }))),
                    run: key => drawer.setFor("voice_speeds", key ? Number(key) : null)
                })
            }

            Gap {}
            SettingRow {
                iconName: "mute"
                title: qsTr("Mute notifications")
                toggles: true
                on: !!drawer.info.muted
                onClicked: on ? Core.send({ do: "mute", chat: drawer.info.id }) : Ui.dialog("mute", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow {
                visible: !!drawer.info.awaitable
                iconName: "eye"
                title: qsTr("Tell me when online")
                text: qsTr("One notification, while you have WhatsLight in front of you yourself")
                toggles: true
                on: !!drawer.info.awaited
                onClicked: Core.send({ do: "tell_online", chat: drawer.info.id, on: !on })
            }
            SettingRow {
                iconName: "music"
                title: qsTr("Notification tone")
                text: Ui.settings.tones[drawer.info.id] ? Tones.name(Ui.settings.tones[drawer.info.id]) : qsTr("The same as for all chats")
                arrow: true
                onClicked: Ui.dialog("tone", { title: qsTr("Notification tone"), chosen: Ui.settings.tones[drawer.info.id] || "", follows: true, run: tone => drawer.setFor("tones", tone || null) })
            }
            SettingRow {
                iconName: "palette"
                title: qsTr("Chat theme")
                text: Ui.lookOf(drawer.info.id).own ? Looks.theme(Ui.lookOf(drawer.info.id).theme).name : qsTr("The same as for all chats")
                arrow: true
                onClicked: Ui.dialog("chatTheme", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow {
                readonly property var names: ({ opened: qsTr("When I open the chat"), answered: qsTr("With an answer"), never: qsTr("Never") })
                readonly property string own: Ui.settings.receipts_for[drawer.info.id] || ""
                visible: !drawer.info.channel && !drawer.info.me
                iconName: "mail-read"
                title: qsTr("Send read receipts")
                text: names[own] || qsTr("The same as for all chats")
                arrow: true
                onClicked: Ui.dialog("choose", {
                    title: title, chosen: own,
                    choices: [{ key: "", label: qsTr("The same as for all chats") }].concat(Object.keys(names).map(key => ({ key: key, label: names[key] }))),
                    run: key => drawer.setFor("receipts_for", key || null)
                })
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
            SettingRow {
                visible: !!drawer.info.group
                iconName: "shield"
                title: qsTr("Advanced chat privacy")
                text: qsTr("Keeps others from exporting this chat and from saving its media automatically")
                toggles: true
                on: !!drawer.info.private
                available: !!drawer.info.canEdit
                onClicked: Core.send({ do: "chat_privacy", chat: drawer.info.id, on: !on })
            }
            SettingRow {
                visible: !drawer.info.channel
                iconName: "lock"
                title: qsTr("Encryption")
                text: drawer.isPerson && !drawer.info.me ? qsTr("Messages and calls are end-to-end encrypted. Click to verify") : qsTr("Messages and calls are end-to-end encrypted")
                arrow: drawer.isPerson && !drawer.info.me
                onClicked: if (arrow) Ui.dialog("securityCode", { id: drawer.info.id, title: drawer.info.title })
            }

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
            PersonRow {
                visible: !!drawer.info.group && (drawer.info.requests || []).length > 0
                width: parent.width
                iconName: "hand"
                title: qsTr("Requests to join")
                text: (drawer.info.requests || []).map(person => person.name.replace(/^~/, "")).join(", ")
                note: visible ? drawer.info.requests.length : ""
                onClicked: drawer.page = "requests"
            }
            PersonRow { visible: !!drawer.info.canAdd; width: parent.width; iconName: "person-add"; title: qsTr("Add member"); onClicked: drawer.addMembers() }
            PersonRow { visible: !!drawer.info.canShare; width: parent.width; iconName: "link"; title: qsTr("Invite to group via link"); onClicked: { Core.send({ do: "invite_link", chat: drawer.info.id }); Ui.dialog("inviteLink", { chat: drawer.info.id }) } }
            Repeater {
                model: drawer.info.members.slice(0, 10)
                PersonRow {
                    required property var modelData
                    width: column.width
                    person: modelData.id
                    title: modelData.name
                    text: drawer.memberText(modelData)
                    note: modelData.admin ? qsTr("Group admin") : ""
                    onClicked: drawer.memberMenu(modelData, 120, 40, this)
                    onMenuWanted: (x, y, from) => drawer.memberMenu(modelData, x, y, from)
                }
            }
            PushButton { x: 12; visible: drawer.info.members.length > 10; flat: true; text: qsTr("View all (%1 more)").arg(drawer.info.members.length - 10); onClicked: drawer.page = "members" }
            SettingRow { visible: !!drawer.info.group && (drawer.info.past || []).length > 0; iconName: "history"; title: qsTr("View past members"); arrow: true; onClicked: drawer.page = "past" }

            Gap {}
            SettingRow {
                visible: !drawer.info.channel && drawer.known
                iconName: "list"
                title: qsTr("Lists")
                text: Ui.more.lists.filter(list => (drawer.info.lists || []).includes(list.id)).map(list => list.name).join(", ")
                arrow: true
                onClicked: Ui.dialog("lists", { chats: [drawer.info.id], title: drawer.info.title })
            }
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
            SettingRow {
                visible: !drawer.info.channel
                iconName: "save"
                title: drawer.exporting ? qsTr("Stop the export") : qsTr("Export chat")
                text: !drawer.exporting ? "" : drawer.exporting.files ? qsTr("%1 messages, %2 files so far").arg(drawer.exporting.messages).arg(drawer.exporting.files) : qsTr("%1 messages so far").arg(drawer.exporting.messages)
                onClicked: drawer.exporting ? Core.send({ do: "cancel_export" }) : Ui.dialog("exportChat", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow { iconName: "clear-chat"; title: qsTr("Clear chat"); danger: true; onClicked: Ui.dialog("clear", { chat: drawer.info.id, title: drawer.info.title, group: drawer.info.group }) }
            SettingRow {
                visible: drawer.isPerson && !drawer.info.me
                iconName: "block"
                danger: true
                title: drawer.info.blocked ? qsTr("Unblock %1").arg(drawer.info.title) : qsTr("Block %1").arg(drawer.info.title)
                onClicked: drawer.info.blocked ? Core.send({ do: "block", chat: drawer.info.id, on: false }) : Ui.dialog("block", { chat: drawer.info.id, title: drawer.info.title })
            }
            SettingRow {
                visible: !drawer.info.me && !drawer.info.channel
                iconName: "report"
                danger: true
                title: drawer.info.group ? qsTr("Report group") : qsTr("Report %1").arg(drawer.info.title)
                onClicked: Ui.dialog("report", { chat: drawer.info.id, title: drawer.info.title, group: drawer.info.group })
            }
            SettingRow { visible: drawer.runs && drawer.channel.role === "owner"; iconName: "delete"; danger: true; title: qsTr("Delete channel"); onClicked: Ui.dialog("deleteChannel", { chat: drawer.info.id, title: drawer.info.title }) }
            SettingRow { visible: !!drawer.info.leavable && !drawer.runs; iconName: "logout"; danger: true; title: drawer.info.channel ? qsTr("Unfollow") : qsTr("Exit group"); onClicked: Ui.dialog("leave", { chat: drawer.info.id, title: drawer.info.title, channel: drawer.info.channel }) }
            SettingRow { visible: !drawer.info.leavable && !drawer.info.channel; iconName: "delete"; danger: true; title: drawer.info.group ? qsTr("Delete group") : qsTr("Delete chat"); onClicked: Ui.dialog("deleteChat", { chat: drawer.info.id, title: drawer.info.title, group: drawer.info.group }) }
        }
    }
}
