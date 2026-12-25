import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// Creates the dialogs by name. Each lives only as long as it is open.
Item {
    id: dialogs

    property var current: null

    // Either one of the short ones below, or "newEvent" from NewEventDialog.qml
    function show(name, data) {
        const component = components[name] || Qt.createComponent("WhatsLight", name[0].toUpperCase() + name.slice(1) + "Dialog")
        if (component.status !== Component.Ready)
            return console.warn("no dialog called", name, component.errorString())
        if (current)
            current.close()
        current = component.createObject(dialogs, { given: data })
        current.open()
    }

    readonly property var components: ({
        mute: mute, disappearing: disappearing, block: block, clear: clear, leave: leave, deleteChat: deleteChat,
        deleteChats: deleteChats, deleteList: deleteList, forgetContact: forgetContact,
        markAllRead: markAllRead, unlink: unlink, reaction: reaction, forward: forward, deleteMessages: deleteMessages,
        contacts: contacts, saveContact: saveContact, callAgain: callAgain, joinSubgroup: joinSubgroup, choose: choose, input: input, sendTo: sendTo, wallpaper: wallpaper, clearCache: clearCache, shortcuts: shortcuts,
        about: about, photoStatus: photoStatus, muteStatus: muteStatus, deleteStatus: deleteStatus,
        unlinkGroup: unlinkGroup, deactivateCommunity: deactivateCommunity, findChannel: findChannel, newChannel: newChannel, deleteChannel: deleteChannel, addMembers: addMembers, inviteLink: inviteLink,
        speech: speech, removeMember: removeMember, reactions: reactions, votes: votes, invite: invite, joinCall: joinCall, newCall: newCall, callLink: callLink, person: person,
        newCallLink: newCallLink, clearCalls: clearCalls
    })

    Component {
        id: mute
        Dialog {
            id: dialog
            property var given: ({})
            property int seconds: 8 * 3600
            title: qsTr("Mute notifications")
            text: qsTr("No one else in this chat will see that you muted it, and you will still be notified if you are mentioned.")
            confirm: qsTr("Mute")
            onConfirmed: Core.send({ do: "mute", chat: given.chat, seconds: seconds })
            Repeater {
                model: [{ text: qsTr("8 hours"), seconds: 8 * 3600 }, { text: qsTr("1 week"), seconds: 7 * 86400 }, { text: qsTr("Always"), seconds: 0 }]
                Choice { required property var modelData; text: modelData.text; checked: dialog.seconds === modelData.seconds; onClicked: dialog.seconds = modelData.seconds }
            }
        }
    }
    // Offers the speech model, shows the download and closes once it is there
    Component {
        id: speech
        Dialog {
            id: dialog
            property var given: ({})
            readonly property var state_: Core.state.speech
            readonly property var chosen: state_.models.find(model => model.id === state_.model)
            readonly property var loading: state_.models.find(model => model.percent !== null) || null
            title: qsTr("Transcribe voice messages")
            text: qsTr("Voice messages are turned into text on this computer and are never sent anywhere. This needs a speech model, which is downloaded once from GitHub and can be deleted in the settings.")
            confirm: loading ? "" : qsTr("Download %1").arg(chosen.size)
            cancel: loading ? "" : qsTr("Cancel")
            closePolicy: loading ? Controls.Popup.NoAutoClose : Controls.Popup.CloseOnEscape | Controls.Popup.CloseOnPressOutside
            function accept() { Core.send({ do: "load_model", model: state_.model }) }
            onClosed: if (given.waiting && !state_.ready && !loading) Core.send({ do: "cancel_model" })
            readonly property bool done: chosen.installed
            onDoneChanged: if (done) close()
            Repeater {
                model: dialog.loading ? [] : dialog.state_.models
                Item {
                    id: option
                    required property var modelData
                    width: parent.width
                    height: 56
                    CheckMark { anchors.verticalCenter: parent.verticalCenter; round: true; checked: dialog.state_.model === option.modelData.id }
                    Column {
                        x: 36
                        width: parent.width - x
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 2
                        Label { width: parent.width; text: option.modelData.name + ", " + option.modelData.size; size: 15 }
                        Label { width: parent.width; text: option.modelData.text; size: 13.5; dim: true }
                    }
                    HoverHandler { cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: Ui.set("speech_model", option.modelData.id) }
                }
            }
            SettingRow {
                visible: !dialog.loading && dialog.state_.languages.length > 0
                margin: -16
                title: qsTr("Language of the voice messages")
                value: dialog.state_.languageName
                onClicked: Ui.menu(dialog.state_.languages.map(language => ({ text: language.label, run: () => Ui.set("speech_language", language.key) })), this, width - 220, 40)
            }
            Column {
                width: parent.width
                visible: !!dialog.loading
                spacing: 10
                Label { width: parent.width; text: dialog.loading ? qsTr("Downloading %1, %2 %").arg(dialog.loading.name).arg(dialog.loading.percent) : ""; size: 14.5 }
                Rectangle {
                    width: parent.width
                    height: 4
                    radius: 2
                    color: Theme.surfaceEmphasized
                    Rectangle { height: 4; radius: 2; color: Theme.accent; width: dialog.loading ? parent.width * dialog.loading.percent / 100 : 0; Behavior on width { NumberAnimation { duration: 200 } } }
                }
                Row {
                    anchors.right: parent.right
                    spacing: 10
                    topPadding: 8
                    PushButton { outlined: true; text: qsTr("Stop"); onClicked: { Core.send({ do: "cancel_model" }); dialog.close() } }
                    PushButton { text: qsTr("Continue in the background"); onClicked: dialog.close() }
                }
            }
        }
    }
    Component {
        id: disappearing
        Dialog {
            id: dialog
            property var given: ({})
            property int seconds: given.seconds || 0
            title: qsTr("Disappearing messages")
            text: qsTr("New messages in this chat disappear for everyone after this time.")
            confirm: qsTr("Save")
            onConfirmed: Core.send({ do: "disappearing", chat: given.chat, seconds: seconds })
            Repeater {
                model: [{ text: qsTr("24 hours"), seconds: 86400 }, { text: qsTr("7 days"), seconds: 604800 }, { text: qsTr("90 days"), seconds: 7776000 }, { text: qsTr("Off"), seconds: 0 }]
                Choice { required property var modelData; text: modelData.text; checked: dialog.seconds === modelData.seconds; onClicked: dialog.seconds = modelData.seconds }
            }
        }
    }
    Component {
        id: block
        Dialog {
            property var given: ({})
            title: qsTr("Block %1?").arg(given.title)
            text: qsTr("This person won't be able to message or call you. They won't know you blocked them.")
            confirm: qsTr("Block")
            danger: true
            onConfirmed: Core.send({ do: "block", chat: given.chat, on: true })
        }
    }
    Component {
        id: clear
        Dialog {
            property var given: ({})
            title: given.group ? qsTr("Clear \"%1\" chat?").arg(given.title) : qsTr("Clear chat with %1?").arg(given.title)
            text: qsTr("This chat will be empty but will remain in your chat list.")
            confirm: qsTr("Clear chat")
            danger: true
            onConfirmed: Core.send({ do: keep.checked ? "clear_chat_keeping" : "clear_chat", chat: given.chat })
            Choice { id: keep; box: true; text: qsTr("Keep starred messages"); onClicked: checked = !checked }
        }
    }
    Component {
        id: deleteChats
        Dialog {
            property var given: ({})
            title: given.chats.length === 1 ? qsTr("Delete this chat?") : qsTr("Delete %1 chats?").arg(given.chats.length)
            text: qsTr("Messages will be removed from all devices. You stay in the groups among them.")
            confirm: qsTr("Delete")
            danger: true
            onConfirmed: {
                Core.send({ do: "several", chats: given.chats, request: { do: "delete_chat" }, text: given.chats.length === 1 ? qsTr("Chat deleted") : qsTr("%1 chats deleted").arg(given.chats.length) })
                Ui.stopPicking()
            }
        }
    }
    Component {
        id: deleteList
        Dialog {
            property var given: ({})
            title: qsTr("Delete list \"%1\"?").arg(given.name)
            text: qsTr("The chats in it are not deleted.")
            confirm: qsTr("Delete list")
            danger: true
            onConfirmed: Core.send({ do: "delete_list", id: given.id })
        }
    }
    Component {
        id: forgetContact
        Dialog {
            property var given: ({})
            title: qsTr("Delete %1 from your contacts?").arg(given.title)
            text: qsTr("The contact is also deleted from the address book of your phone if it was synced. The chat stays.")
            confirm: qsTr("Delete")
            danger: true
            onConfirmed: Core.send({ do: "forget_contact", id: given.id })
        }
    }
    Component {
        id: leave
        Dialog {
            property var given: ({})
            title: given.channel ? qsTr("Unfollow %1?").arg(given.title) : qsTr("Exit \"%1\" group?").arg(given.title)
            text: given.channel ? "" : qsTr("Only group admins will be notified that you left the group.")
            confirm: given.channel ? qsTr("Unfollow") : qsTr("Exit group")
            danger: true
            onConfirmed: Core.send({ do: "leave_chat", chat: given.chat })
        }
    }
    Component {
        id: deleteChat
        Dialog {
            property var given: ({})
            title: given.group ? qsTr("Delete \"%1\" group?").arg(given.title) : qsTr("Delete chat with %1?").arg(given.title)
            text: qsTr("Messages will be removed from all devices.")
            confirm: qsTr("Delete chat")
            danger: true
            onConfirmed: { Core.send({ do: "delete_chat", chat: given.chat }); if (Ui.drawer) Ui.closeDrawer() }
        }
    }
    Component {
        id: markAllRead
        Dialog {
            property var given: ({})
            title: qsTr("Mark all chats as read?")
            confirm: qsTr("Mark as read")
            onConfirmed: Core.send({ do: "mark_all_read" })
        }
    }
    Component {
        id: unlink
        Dialog {
            property var given: ({})
            title: qsTr("Log out?")
            text: qsTr("WhatsLight is removed from your linked devices, and the messages on this computer are deleted. Nothing changes on your phone.")
            confirm: qsTr("Log out")
            danger: true
            onConfirmed: Core.send({ do: "unlink" })
        }
    }
    Component {
        id: reaction
        Dialog {
            id: dialog
            property var given: ({})
            wide: 420
            margin: 12
            cancel: ""
            EmojiGrid { width: parent.width; height: 360; onChosen: emoji => { Core.send({ do: "react", message: dialog.given.message, emoji: emoji }); dialog.close() } }
        }
    }
    Component {
        id: forward
        Dialog {
            id: dialog
            property var given: ({})
            property int most: 5
            title: given.messages.length > 1 ? qsTr("Forward messages to") : qsTr("Forward message to")
            confirm: qsTr("Send")
            ready: people.chosenIds.length > 0
            onOpened: Core.send({ do: "forward_limit", messages: given.messages })
            onConfirmed: {
                Core.send({ do: "forward", messages: given.messages, chats: people.chosenIds })
                if (words.text.trim())
                    for (const chat of people.chosenIds)
                        Core.send({ do: "send_text", chat: chat, text: words.text.trim() })
                Ui.stopSelecting()
            }
            Connections { target: Core; function onHappened(name, data) { if (name === "forward_limit") dialog.most = data.limit } }
            PeopleList { id: people; x: -20; width: parent.width + 40; height: 380; choosing: true; chats: true; most: dialog.most }
            LineField { id: words; width: parent.width; visible: dialog.ready; placeholderText: qsTr("Add a message (optional)") }
        }
    }
    Component {
        id: deleteMessages
        Dialog {
            id: dialog
            property var given: ({})
            title: given.messages.length > 1 ? qsTr("Delete %1 messages?").arg(given.messages.length) : qsTr("Delete message?")
            cancel: ""
            Column {
                anchors.right: parent.right
                spacing: 10
                function remove(everyone) {
                    Core.send({ do: "delete", messages: dialog.given.messages, everyone: everyone })
                    Ui.stopSelecting()
                    dialog.close()
                }
                Label {
                    width: dialog.width - 48
                    visible: !!dialog.given.admin && !dialog.given.everyone
                    text: qsTr("As a group admin you can delete this message for everyone. They will see that you did.")
                    size: 14.5
                    dim: true
                    wrapMode: Text.Wrap
                    elide: Text.ElideNone
                }
                PushButton { anchors.right: parent.right; visible: !!dialog.given.everyone || !!dialog.given.admin; outlined: true; danger: true; text: qsTr("Delete for everyone"); onClicked: parent.remove(true) }
                PushButton { anchors.right: parent.right; outlined: true; danger: true; text: qsTr("Delete for me"); onClicked: parent.remove(false) }
                PushButton { anchors.right: parent.right; outlined: true; text: qsTr("Cancel"); onClicked: dialog.close() }
            }
        }
    }
    Component {
        id: contacts
        Dialog {
            id: dialog
            property var given: ({})
            title: qsTr("Contacts")
            cancel: qsTr("Close")
            Repeater {
                model: dialog.given.people
                PersonRow {
                    required property var modelData
                    width: parent.width
                    margin: 0
                    person: modelData.id
                    title: modelData.name
                    text: modelData.phone
                    onClicked: { dialog.close(); modelData.id ? Ui.openChat(modelData.id) : Desktop.copy(modelData.phone) }
                }
            }
        }
    }
    Component {
        id: saveContact
        Dialog {
            property var given: ({})
            title: qsTr("Save contact")
            text: given.phone || ""
            confirm: qsTr("Save")
            ready: contactName.text.trim() !== ""
            onOpened: contactName.forceActiveFocus()
            onConfirmed: Core.send({ do: "save_contact", id: given.id, name: contactName.text.trim(), phone: sync.on })
            LineField { id: contactName; width: parent.width; text: given.name || ""; placeholderText: qsTr("Name") }
            SettingRow { id: sync; margin: -16; title: qsTr("Sync contact to phone"); toggles: true; onClicked: on = !on }
        }
    }
    Component {
        id: callAgain
        Dialog {
            property var given: ({})
            title: given.video ? qsTr("Video call %1?").arg(given.title) : qsTr("Call %1?").arg(given.title)
            text: given.group ? qsTr("It rings for everyone in this group") : ""
            confirm: qsTr("Call")
            onConfirmed: Core.send({ do: "call", chat: given.chat, video: given.video })
        }
    }
    Component {
        id: joinSubgroup
        Dialog {
            property var given: ({})
            title: qsTr("Join \"%1\"?").arg(given.title)
            confirm: qsTr("Join group")
            onConfirmed: Core.send({ do: "join_subgroup", community: given.community, group: given.group })
        }
    }
    Component {
        id: choose
        Dialog {
            id: dialog
            property var given: ({})
            title: given.title
            cancel: qsTr("Close")
            Repeater {
                model: dialog.given.choices
                Choice { required property var modelData; text: modelData.label; checked: dialog.given.chosen === modelData.key; onClicked: { dialog.given.run(modelData.key); dialog.close() } }
            }
        }
    }
    Component {
        id: input
        Dialog {
            property var given: ({})
            title: given.title
            text: given.note || ""
            confirm: qsTr("Save")
            ready: !!given.empty || field.text.trim() !== ""
            onOpened: { field.text = given.text || ""; field.forceActiveFocus() }
            onConfirmed: given.run(field.text)
            LineField { id: field; width: parent.width; maximumLength: given.most || 32767; placeholderText: given.hint || "" }
        }
    }
    Component {
        id: sendTo
        Dialog {
            property var given: ({}) // {title, text}
            title: given.title
            confirm: qsTr("Send")
            ready: receivers.chosenIds.length > 0
            onConfirmed: {
                for (const chat of receivers.chosenIds)
                    Core.send({ do: "send_text", chat: chat, text: given.text })
                Ui.toast(receivers.chosenIds.length === 1 ? qsTr("Sent to 1 chat") : qsTr("Sent to %1 chats").arg(receivers.chosenIds.length))
            }
            PeopleList { id: receivers; x: -20; width: parent.width + 40; height: 380; choosing: true; chats: true; most: 5 }
        }
    }
    Component {
        id: muteStatus
        Dialog {
            property var given: ({}) // {id, name}
            title: qsTr("Mute the status of %1?").arg(given.name.replace(/^~/, ""))
            text: qsTr("New status updates of this person move to the muted ones at the bottom of the list.")
            confirm: qsTr("Mute")
            onConfirmed: Core.send({ do: "mute_status", person: given.id, on: true })
        }
    }
    Component {
        id: deleteStatus
        Dialog {
            property var given: ({}) // {id}
            title: qsTr("Delete this status update?")
            text: qsTr("It is also deleted for everyone who received it.")
            confirm: qsTr("Delete")
            danger: true
            onConfirmed: Core.send({ do: "delete_status", id: given.id })
        }
    }
    Component {
        id: unlinkGroup
        Dialog {
            property var given: ({}) // {community, group, title, name}
            title: qsTr("Remove \"%1\" from %2?").arg(given.title).arg(given.name)
            text: qsTr("The group goes on by itself, with its members and messages.")
            confirm: qsTr("Remove")
            danger: true
            onConfirmed: Core.send({ do: "unlink_group", community: given.community, group: given.group })
        }
    }
    Component {
        id: deactivateCommunity
        Dialog {
            property var given: ({}) // {community, title}
            title: qsTr("Deactivate %1?").arg(given.title)
            text: qsTr("The community and its announcements are closed for everybody. Its groups go on by themselves. This can't be undone.")
            confirm: qsTr("Deactivate")
            danger: true
            onConfirmed: Core.send({ do: "deactivate_community", community: given.community })
        }
    }
    Component {
        id: findChannel
        Dialog {
            property var given: ({})
            title: qsTr("Find a channel")
            text: qsTr("Paste the link of a channel to see it and to follow it.")
            confirm: qsTr("Find")
            ready: channelLink.text.trim() !== ""
            onOpened: channelLink.forceActiveFocus()
            onConfirmed: Core.send({ do: "find_channel", link: channelLink.text.trim() })
            LineField { id: channelLink; width: parent.width; placeholderText: "https://whatsapp.com/channel/…" }
        }
    }
    Component {
        id: newChannel
        Dialog {
            property var given: ({})
            title: qsTr("New channel")
            text: qsTr("Everybody can find and follow a channel. Followers see neither your phone number nor each other.")
            confirm: qsTr("Create channel")
            ready: channelName.text.trim() !== ""
            onOpened: channelName.forceActiveFocus()
            onConfirmed: Core.send({ do: "create_channel", name: channelName.text.trim(), text: channelText.text.trim() })
            LineField { id: channelName; width: parent.width; maximumLength: 100; placeholderText: qsTr("Channel name") }
            LineField { id: channelText; width: parent.width; maximumLength: 2048; placeholderText: qsTr("Description (optional)") }
        }
    }
    Component {
        id: deleteChannel
        Dialog {
            property var given: ({}) // {chat, title}
            title: qsTr("Delete %1?").arg(given.title)
            text: qsTr("The channel disappears for all of its followers. This can't be undone.")
            confirm: qsTr("Delete channel")
            danger: true
            onConfirmed: { Core.send({ do: "delete_channel", chat: given.chat }); if (Ui.drawer) Ui.closeDrawer() }
        }
    }
    Component {
        id: wallpaper
        Dialog {
            id: dialog
            property var given: ({})
            readonly property string key: Theme.dark ? "wallpaper_dark" : "wallpaper_light"
            title: qsTr("Wallpaper")
            cancel: qsTr("Close")
            Flow {
                width: parent.width
                spacing: 10
                Repeater {
                    model: Theme.dark ? ["default", "#1b2a22", "#17262e", "#1c2133", "#2a1c2b", "#2e1e1e", "#2b2719", "#1e2b2b", "#0f0f0f", "#26292b"]
                                      : ["default", "#d9efe0", "#d3e8f0", "#dcdff5", "#f0dced", "#f7dcdc", "#f7eecb", "#d5efec", "#ffffff", "#e3e6e8"]
                    Rectangle {
                        id: colour
                        required property string modelData
                        width: 74
                        height: 74
                        radius: 12
                        color: modelData === "default" ? Theme.wallpaperDefault : modelData
                        border { width: Ui.settings[dialog.key] === modelData ? 3 : 1; color: Ui.settings[dialog.key] === modelData ? Theme.accent : Theme.outline }
                        Label { anchors.centerIn: parent; visible: colour.modelData === "default"; text: qsTr("Default"); size: 12.5; dim: true }
                        HoverHandler { cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: Ui.set(dialog.key, colour.modelData) }
                    }
                }
            }
            SettingRow { margin: -16; title: qsTr("Show pattern"); toggles: true; on: Ui.settings.doodles; onClicked: Ui.set("doodles", !on) }
        }
    }
    Component {
        id: clearCache
        Dialog {
            property var given: ({})
            title: qsTr("Delete downloaded files?")
            text: qsTr("Photos, videos and stickers are loaded again when you open them, as long as your phone still has them. Files you saved elsewhere stay.")
            confirm: qsTr("Delete")
            danger: true
            onConfirmed: Core.send({ do: "clear_cache" })
        }
    }
    Component {
        id: shortcuts
        Dialog {
            property var given: ({})
            title: qsTr("Keyboard shortcuts")
            cancel: qsTr("Close")
            wide: 620
            Grid {
                width: parent.width
                columns: 2
                columnSpacing: 30
                rowSpacing: 10
                Repeater {
                    model: [
                        [qsTr("New chat"), "Ctrl N"], [qsTr("New group"), "Ctrl Shift N"], [qsTr("Search"), "Ctrl K"], [qsTr("Search in chat"), "Ctrl F"],
                        [qsTr("Next chat"), "Ctrl Tab"], [qsTr("Previous chat"), "Ctrl Shift Tab"], [qsTr("Close chat"), "Esc"], [qsTr("Archive chat"), "Ctrl Shift E"],
                        [qsTr("Mark as unread"), "Ctrl Shift U"], [qsTr("Mute"), "Ctrl Shift M"], [qsTr("Pin chat"), "Ctrl Shift P"], [qsTr("Settings"), "Ctrl ,"],
                        [qsTr("Emoji"), "Ctrl E"], [qsTr("Edit last message"), "↑"], [qsTr("Contact info"), "Ctrl I"], [qsTr("Quit"), "Ctrl Q"]
                    ]
                    Item {
                        id: shortcut
                        required property var modelData
                        width: 270
                        height: 28
                        Label { anchors.verticalCenter: parent.verticalCenter; text: shortcut.modelData[0]; size: 14 }
                        Row {
                            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                            spacing: 4
                            Repeater {
                                model: shortcut.modelData[1].split(" ")
                                Rectangle {
                                    id: cap
                                    required property string modelData
                                    width: Math.max(26, capText.implicitWidth + 12)
                                    height: 24
                                    radius: 6
                                    color: Theme.surfaceHighlight
                                    Label { id: capText; anchors.centerIn: parent; text: cap.modelData; size: 12 }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Component {
        id: about
        Dialog {
            property var given: ({})
            cancel: qsTr("Close")
            Image { anchors.horizontalCenter: parent.horizontalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(88, 88) }
            Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("WhatsLight %1").arg(Desktop.version); size: 20; topPadding: 8 }
            Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; elide: Text.ElideNone; size: 14; dim: true
                    text: qsTr("A native client for WhatsApp on Linux. It is an independent project and not connected to WhatsApp or Meta. WhatsApp is a trademark of its owner.") }
            Label { width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; elide: Text.ElideNone; size: 13; dim: true
                    text: qsTr("Built with Qt, whatsapp-rust and parts of ZapFast. Icons from Material Icons.") }
        }
    }
    Component {
        id: photoStatus
        Dialog {
            property var given: ({})
            title: qsTr("Photo status")
            confirm: qsTr("Post")
            onConfirmed: Core.send({ do: "send_status", text: captionField.text.trim(), path: given.path })
            Image { width: parent.width; height: 320; source: Pictures.whole(given.path); sourceSize: Qt.size(width * Screen.devicePixelRatio, 320 * Screen.devicePixelRatio); fillMode: Image.PreserveAspectFit }
            LineField { id: captionField; width: parent.width; placeholderText: qsTr("Add a caption") }
            AudienceNote { topPadding: 8 }
        }
    }
    Component {
        id: addMembers
        Dialog {
            property var given: ({})
            title: qsTr("Add member")
            confirm: qsTr("Add")
            ready: memberList.chosenIds.length > 0
            onConfirmed: Core.send({ do: "add_members", chat: given.chat, members: memberList.chosenIds, history: history.checked })
            PeopleList { id: memberList; x: -20; width: parent.width + 40; height: 380; choosing: true; without: (given.members || []).reduce((all, id) => { all[id] = true; return all }, {}) }
            Choice { id: history; visible: !!given.history; box: true; text: qsTr("Send them the latest messages of the group"); onClicked: checked = !checked }
        }
    }
    Component {
        id: inviteLink
        Dialog {
            id: dialog
            property var given: ({})
            readonly property string link: Core.state.info ? Core.state.info.inviteLink || "" : ""
            readonly property var code: Core.state.info && Core.state.info.inviteCode || ({ size: 0, bits: "" })
            title: qsTr("Invite to group via link")
            text: qsTr("Anyone with WhatsApp can use this link to join the group. Only share it with people you trust.")
            cancel: qsTr("Close")
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 220
                height: 220
                radius: 16
                color: "white"
                border { width: 1; color: Theme.divider }
                Image {
                    anchors.centerIn: parent
                    width: dialog.code.size ? Math.floor(188 / dialog.code.size) * dialog.code.size : 0
                    height: width
                    smooth: false
                    source: dialog.code.bits ? Pictures.qr(dialog.code.bits, "#122e31") : ""
                }
            }
            Label { width: parent.width; topPadding: 8; horizontalAlignment: Text.AlignHCenter; text: dialog.link || qsTr("Loading"); size: 15; color: Theme.link; wrapMode: Text.WrapAnywhere; elide: Text.ElideNone }
            SettingRow { margin: -10; iconName: "send"; title: qsTr("Send link via WhatsApp"); available: !!dialog.link; onClicked: { const link = dialog.link; Ui.dialog("sendTo", { title: qsTr("Send link to"), text: link }) } }
            SettingRow { margin: -10; iconName: "copy"; title: qsTr("Copy link"); available: !!dialog.link; onClicked: { Desktop.copy(dialog.link); Ui.toast(qsTr("Link copied")) } }
            SettingRow { margin: -10; iconName: "refresh"; title: qsTr("Reset link"); danger: true; available: !!dialog.link; onClicked: Core.send({ do: "invite_link", chat: dialog.given.chat, reset: true }) }
        }
    }
    Component {
        id: removeMember
        Dialog {
            property var given: ({})
            title: qsTr("Remove %1 from \"%2\" group?").arg(given.name).arg(given.title)
            confirm: qsTr("Remove")
            danger: true
            onConfirmed: Core.send({ do: "member", chat: given.chat, member: given.member, change: "remove" })
        }
    }
    Component {
        id: reactions
        Dialog {
            id: dialog
            property var given: ({})
            title: given.people.length === 1 ? qsTr("1 reaction") : qsTr("%1 reactions").arg(given.people.length)
            wide: 380
            cancel: qsTr("Close")
            SmoothList {
                width: parent.width
                height: Math.min(360, contentHeight)
                model: dialog.given.people
                delegate: Item {
                    id: entry
                    required property var modelData
                    width: ListView.view.width
                    height: 64
                    PersonRow {
                        anchors.fill: parent
                        margin: 0
                        person: entry.modelData.id
                        title: entry.modelData.name
                        text: entry.modelData.me ? qsTr("Click to remove") : ""
                        onClicked: if (entry.modelData.me) { Core.send({ do: "react", message: dialog.given.message, emoji: "" }); dialog.close() }
                    }
                    Text { anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } text: entry.modelData.emoji; font.pointSize: Theme.points(22); renderType: Text.NativeRendering }
                }
            }
        }
    }
    Component {
        id: votes
        Dialog {
            id: dialog
            property var given: ({})
            title: given.question
            cancel: qsTr("Close")
            SmoothPage {
                width: parent.width
                height: Math.min(420, voteColumn.height)
                contentHeight: voteColumn.height
                Column {
                    id: voteColumn
                    width: parent.width
                    Repeater {
                        model: dialog.given.options
                        Column {
                            id: option
                            required property var modelData
                            width: voteColumn.width
                            Item {
                                width: parent.width
                                height: 40
                                Label { width: parent.width - 80; anchors.verticalCenter: parent.verticalCenter; text: option.modelData.text; size: 15; strong: true }
                                Label { anchors { right: parent.right; verticalCenter: parent.verticalCenter } text: option.modelData.votes === 1 ? qsTr("1 vote") : qsTr("%1 votes").arg(option.modelData.votes || 0); size: 13; dim: true }
                            }
                            Repeater { model: option.modelData.people; PersonRow { required property var modelData; width: option.width; margin: 0; person: modelData.id; title: modelData.name; text: modelData.time } }
                        }
                    }
                }
            }
        }
    }
    Component {
        id: invite
        Dialog {
            id: dialog
            property var given: ({})
            readonly property var found: Core.state.invite || ({})
            title: found.error ? qsTr("Couldn't open the invite") : found.title || qsTr("Loading")
            text: found.error || (found.members ? qsTr("Group · %1 members").arg(found.members) : "")
            confirm: found.error || !found.title ? "" : found.member ? qsTr("Open chat") : found.approval ? qsTr("Request to join") : qsTr("Join group")
            ready: !found.joining
            onConfirmed: found.member ? Ui.openChat(found.id) : Core.send({ do: "join_invite", code: found.code })
            onClosed: Core.send({ do: "close_invite" })
            Label { width: parent.width; visible: text; text: dialog.found.text || ""; wrapMode: Text.Wrap; maximumLineCount: 8; size: 14 }
        }
    }
    Component {
        id: joinCall
        Dialog {
            property var given: ({})
            title: qsTr("Join with a link")
            confirm: qsTr("Join")
            ready: callAddress.text.trim() !== ""
            onOpened: callAddress.forceActiveFocus()
            onConfirmed: Core.send({ do: "open_link", link: callAddress.text.trim() })
            LineField { id: callAddress; width: parent.width; placeholderText: "https://call.whatsapp.com/…" }
        }
    }
    Component {
        id: callLink
        Dialog {
            property var given: ({})
            title: given.video ? qsTr("Join this video call?") : qsTr("Join this voice call?")
            confirm: qsTr("Join")
            onConfirmed: Core.send({ do: "join_call", token: given.token, video: given.video })
        }
    }
    Component {
        id: clearCalls
        Dialog {
            property var given: ({})
            title: qsTr("Clear call history?")
            text: qsTr("The list on this computer becomes empty. Your phone keeps its own.")
            confirm: qsTr("Clear")
            danger: true
            onConfirmed: Core.send({ do: "forget_calls" })
        }
    }
    Component {
        id: newCallLink
        Dialog {
            id: linkDialog
            property var given: ({})
            property bool video: true
            property string link
            function create(film) {
                video = film
                link = ""
                Core.send({ do: "create_call_link", video: film })
            }
            title: qsTr("New call link")
            text: qsTr("Anybody with WhatsApp can use this link to join the call. Share it only with people you trust.")
            cancel: qsTr("Close")
            onOpened: create(true)
            Connections { target: Core; function onHappened(name, data) { if (name === "own_call_link" && data.video === linkDialog.video) linkDialog.link = data.link } }
            Row {
                spacing: 8
                FilterChip { text: qsTr("Video"); chosen: linkDialog.video; onClicked: if (!chosen) linkDialog.create(true) }
                FilterChip { text: qsTr("Voice"); chosen: !linkDialog.video; onClicked: if (!chosen) linkDialog.create(false) }
            }
            Label { width: parent.width; topPadding: 10; bottomPadding: 6; text: linkDialog.link || qsTr("Creating the link…"); size: 15; color: linkDialog.link ? Theme.link : Theme.contentDimSolid; wrapMode: Text.WrapAnywhere; elide: Text.ElideNone }
            SettingRow { margin: -16; available: !!linkDialog.link; iconName: "forwarded"; title: qsTr("Send in a chat"); onClicked: { linkDialog.close(); Ui.dialog("sendTo", { title: qsTr("Send link to"), text: linkDialog.link }) } }
            SettingRow { margin: -16; available: !!linkDialog.link; iconName: "copy"; title: qsTr("Copy link"); onClicked: { Desktop.copy(linkDialog.link); Ui.toast(qsTr("Link copied")) } }
            SettingRow { margin: -16; available: !!linkDialog.link; iconName: linkDialog.video ? "video" : "call"; title: qsTr("Join the call"); onClicked: { linkDialog.close(); Core.send({ do: "open_link", link: linkDialog.link }) } }
        }
    }
    // Chooses one person from the address book
    Component {
        id: person
        Dialog {
            id: dialog
            property var given: ({}) // {title, chats, run}
            title: given.title
            cancel: qsTr("Cancel")
            PeopleList {
                x: -20
                width: parent.width + 40
                height: 420
                chats: !!dialog.given.chats
                numbers: true
                onPicked: person => { dialog.close(); dialog.given.run(person) }
            }
        }
    }
    Component {
        id: newCall
        Dialog {
            id: dialog
            property var given: ({})
            title: qsTr("New call")
            cancel: qsTr("Close")
            PeopleList {
                x: -20
                width: parent.width + 40
                height: 420
                chats: true
                numbers: true
                onPicked: person => {
                    dialog.close()
                    Ui.menu([
                        { icon: "call", text: qsTr("Voice call"), run: () => Ui.call(person.id, person.title, !!person.group, false) },
                        { icon: "video", text: qsTr("Video call"), run: () => Ui.call(person.id, person.title, !!person.group, true) }
                    ], dialogs, dialogs.width / 2 - 100, dialogs.height / 2 - 40)
                }
            }
        }
    }
}
