import QtQuick
import QtQml
import WhatsLight

// Everything with a shortcut, and what the command palette offers. The list of shortcuts is made from it too.
Item {
    id: commands

    // None in the window of a single chat
    property Item sidebar: null
    required property Item pane
    // Off while something else has the keys
    property bool active: true
    signal paletteWanted()

    readonly property var chat: Ui.chat
    readonly property var settings: Ui.settings || ({})
    readonly property var voice: Core.state.voice || ({})
    readonly property bool plays: !!voice.playing && voice.playing.state === "playing"
    readonly property bool records: !!voice.recording && !!chat && voice.recording.chat === chat.id
    readonly property bool writes: !!chat && !chat.closed && pane.composer.visible

    // The keys count for the message under the pointer, otherwise for the last one that can be seen
    function message(what) {
        const row = Ui.pointed || last()
        if (row)
            row.act(what)
    }
    function last() {
        const view = pane.view
        for (let row = Core.timeline.count - 1; row >= 0; --row) {
            const item = view.itemAtRow(row)
            if (item && item.act)
                return item
        }
        return null
    }
    function panel(name) { pane.composer.panel = pane.composer.panel === name ? "" : name }
    function zoom(by) {
        const steps = [0.8, 0.9, 1, 1.1, 1.25, 1.5]
        const now = settings.zoom || 1
        const next = by === 0 ? 1 : by > 0 ? steps.find(step => step > now) : steps.slice().reverse().find(step => step < now)
        if (!next || next === now)
            return
        Ui.set("zoom", next)
        Ui.offer(qsTr("Zoom %1 % from the next start").arg(Math.round(next * 100)), qsTr("Restart"), () => Desktop.restart())
    }
    function lock() { settings.app_lock ? Core.send({ do: "lock" }) : Ui.dialog("code", { kind: "app_lock" }) }
    function nextAccount() {
        const all = Ui.accounts
        Ui.showAccount(all[(all.findIndex(account => account.shown) + 1) % all.length].id)
    }
    function onChat(request) { Core.send(Object.assign({ chat: chat.id }, request)) }

    // {group, text, icon, keys, when(), run()}. Those with "elsewhere" are only listed: the field to write in and the
    // window of a call look after their keys themselves. "quiet" ones are missing in the list of shortcuts.
    readonly property var list: [
        { group: "chats", text: qsTr("Search chats"), icon: "search", keys: ["Ctrl+F", "Ctrl+K"], when: () => !!sidebar, run: () => sidebar.focusSearch() },
        { group: "chats", text: qsTr("New chat"), icon: "new-chat", keys: ["Ctrl+N"], run: () => { Ui.go("chats"); Ui.push("newChat") } },
        { group: "chats", text: qsTr("New group"), icon: "group-add", keys: ["Ctrl+Shift+N"], run: () => { Ui.go("chats"); Ui.push("newGroup") } },
        { group: "chats", text: qsTr("Next chat"), keys: ["Ctrl+Tab", "Ctrl+]", "Alt+Down"], when: () => !!sidebar, palette: false, run: () => sidebar.step(1) },
        { group: "chats", text: qsTr("Previous chat"), keys: ["Ctrl+Shift+Tab", "Ctrl+[", "Alt+Up"], when: () => !!sidebar, palette: false, run: () => sidebar.step(-1) },
        { group: "chats", text: qsTr("Open chat 1 to 9"), keys: ["Ctrl+1…9"], elsewhere: true },
        { group: "chats", text: Ui.listHidden ? qsTr("Show chat list") : qsTr("Hide chat list"), icon: Ui.listHidden ? "list-show" : "list-hide", keys: ["Alt+H"], when: () => !!sidebar, run: () => Ui.showList(Ui.listHidden) },
        { group: "chats", text: qsTr("Open chat in own window"), icon: "open-in-new", keys: ["Ctrl+Shift+O"], when: () => !!chat && !!sidebar && !chat.locked, run: () => Ui.openWindow(chat.id) },
        { group: "chats", text: qsTr("Close chat"), icon: "close", keys: ["Ctrl+W", "Ctrl+F4"], when: () => !!chat, run: () => Ui.closeChat() },
        { group: "chats", text: qsTr("Archive chat"), icon: "archive", keys: ["Ctrl+Shift+A"], when: () => !!chat && !chat.channel, run: () => onChat({ do: "archive", on: !chat.archived }) },
        { group: "chats", text: qsTr("Mute notifications"), icon: "mute", keys: ["Ctrl+Shift+M"], when: () => !!chat, run: () => chat.muted ? onChat({ do: "mute" }) : Ui.dialog("mute", { chat: chat.id, title: chat.title }) },
        { group: "chats", text: qsTr("Mark as unread"), icon: "mail-unread", keys: ["Ctrl+Shift+U"], when: () => !!chat && !chat.channel, run: () => onChat({ do: "mark_unread" }) },
        { group: "chats", text: qsTr("Pin chat"), icon: "pin", keys: ["Ctrl+Alt+Shift+P"], when: () => !!chat && !chat.channel, run: () => onChat({ do: "pin", on: !chat.pinned }) },
        { group: "chats", text: qsTr("Add to lists"), icon: "list", keys: ["Ctrl+Alt+Shift+L"], when: () => !!chat && !chat.channel, run: () => Ui.dialog("lists", { chats: [chat.id], title: chat.title }) },
        { group: "chats", text: qsTr("Chat info"), icon: "info", keys: ["Alt+I"], when: () => !!chat, run: () => Ui.drawer === "info" ? Ui.closeDrawer() : Ui.showInfo(chat.id) },
        { group: "chats", text: qsTr("Block"), icon: "block", keys: ["Ctrl+Shift+B"], when: () => !!chat && !chat.group && !chat.channel && !chat.me && !chat.blocked, run: () => Ui.dialog("block", { chat: chat.id, title: chat.title }) },

        { group: "messages", text: qsTr("Search in chat"), icon: "search", keys: ["Ctrl+Shift+F"], when: () => !!chat, run: () => { Ui.drawer = "search" } },
        { group: "messages", text: qsTr("Go to a date"), icon: "calendar", keys: ["Ctrl+G"], when: () => !!chat, run: () => pane.pickDay(0, null) },
        { group: "messages", text: qsTr("Reply"), icon: "undo", keys: ["Alt+R"], when: () => writes, palette: false, run: () => message("reply") },
        { group: "messages", text: qsTr("Reply privately"), icon: "undo", keys: ["Ctrl+Alt+R"], when: () => !!chat && !!chat.group, palette: false, run: () => message("private") },
        { group: "messages", text: qsTr("Forward"), icon: "forwarded", keys: ["Ctrl+Alt+D"], when: () => !!chat, palette: false, run: () => message("forward") },
        { group: "messages", text: qsTr("Star"), icon: "star", keys: ["Alt+8"], when: () => !!chat, palette: false, run: () => message("star") },
        { group: "messages", text: qsTr("Remind me"), icon: "alarm", keys: ["Alt+9"], when: () => !!chat, palette: false, run: () => message("keep_in_mind") },
        { group: "messages", text: qsTr("Take back a message that waits"), icon: "undo", keys: ["Ctrl+Z"], elsewhere: true },
        { group: "messages", text: qsTr("Edit last message"), icon: "edit", keys: ["Ctrl+Up"], elsewhere: true },

        { group: "writing", text: qsTr("Attach"), icon: "add", keys: ["Alt+A"], when: () => writes && !chat.channel, run: () => pane.composer.openAttachments() },
        { group: "writing", text: qsTr("Emoji"), icon: "emoji", keys: ["Ctrl+Shift+E", "Ctrl+E"], when: () => writes, run: () => panel("emoji") },
        { group: "writing", text: qsTr("GIFs"), icon: "gif", keys: ["Ctrl+Shift+G"], when: () => writes, run: () => panel("gif") },
        { group: "writing", text: qsTr("Stickers"), icon: "sticker", keys: ["Ctrl+Shift+S"], when: () => writes, run: () => panel("sticker") },
        { group: "writing", text: qsTr("Record a voice message"), icon: "mic", keys: ["Ctrl+Alt+Shift+R"], when: () => writes && !chat.channel && !voice.recording, run: () => Core.send({ do: "record" }) },
        { group: "writing", text: qsTr("Pause recording"), keys: ["Alt+P"], when: () => records, palette: false, run: () => Core.send({ do: "pause_recording" }) },
        { group: "writing", text: qsTr("Send voice message"), keys: ["Ctrl+Return", "Ctrl+Enter"], when: () => records, palette: false, run: () => pane.composer.sendRecording() },
        { group: "writing", text: qsTr("Voice message faster"), keys: ["Shift+."], when: () => plays, palette: false, run: () => Core.send({ do: "speed", by: 1 }) },
        { group: "writing", text: qsTr("Voice message slower"), keys: ["Shift+,"], when: () => plays, palette: false, run: () => Core.send({ do: "speed", by: -1 }) },

        { group: "text", text: qsTr("Bold"), keys: ["Ctrl+B"], elsewhere: true },
        { group: "text", text: qsTr("Italic"), keys: ["Ctrl+I"], elsewhere: true },
        { group: "text", text: qsTr("Strikethrough"), keys: ["Ctrl+Shift+X"], elsewhere: true },
        { group: "text", text: qsTr("Inline code"), keys: ["Ctrl+Shift+I"], elsewhere: true },
        { group: "text", text: qsTr("Code block"), keys: ["Ctrl+Shift+K"], elsewhere: true },
        { group: "text", text: qsTr("Quote"), keys: ["Ctrl+Shift+."], elsewhere: true },
        { group: "text", text: qsTr("Numbered list"), keys: ["Ctrl+Shift+7"], elsewhere: true },
        { group: "text", text: qsTr("Bulleted list"), keys: ["Ctrl+Shift+8"], elsewhere: true },

        { group: "call", text: qsTr("Mute"), keys: ["Ctrl+Alt+M"], elsewhere: true },
        { group: "call", text: qsTr("Camera"), keys: ["Ctrl+Alt+V"], elsewhere: true },
        { group: "call", text: qsTr("React"), keys: ["Ctrl+Alt+R"], elsewhere: true },
        { group: "call", text: qsTr("Raise hand"), keys: ["Ctrl+Alt+H"], elsewhere: true },
        { group: "call", text: qsTr("Share screen"), keys: ["Ctrl+Alt+S"], elsewhere: true },
        { group: "call", text: qsTr("End call"), keys: ["Ctrl+Alt+W"], elsewhere: true },

        { group: "app", text: qsTr("Command palette"), keys: ["Alt+K"], palette: false, run: () => paletteWanted() },
        { group: "app", text: qsTr("Profile"), icon: "person", keys: ["Ctrl+P"], run: () => Ui.go("profile") },
        { group: "app", text: qsTr("Settings"), icon: "settings", keys: ["Alt+S", "Ctrl+,"], run: () => Ui.go("settings") },
        { group: "app", text: qsTr("Lock WhatsLight"), icon: "lock", keys: ["Alt+L"], run: () => lock() },
        { group: "app", text: qsTr("Next account"), keys: ["Ctrl+Alt+N"], when: () => Ui.accounts.length > 1, palette: false, run: () => nextAccount() },
        { group: "app", text: qsTr("Zoom in"), icon: "zoom-in", keys: ["Ctrl++", "Ctrl+="], run: () => zoom(1) },
        { group: "app", text: qsTr("Zoom out"), icon: "zoom-out", keys: ["Ctrl+-"], run: () => zoom(-1) },
        { group: "app", text: qsTr("Reset zoom"), icon: "zoom-out", keys: ["Ctrl+0"], run: () => zoom(0) },
        { group: "app", text: qsTr("Quit"), icon: "logout", keys: ["Ctrl+Q"], run: () => Qt.quit() },

        { text: qsTr("Add account"), icon: "person-add", run: () => Core.send({ do: "add_account" }) },
        { text: qsTr("New contact"), icon: "person-add", run: () => { Ui.go("chats"); Ui.push("newContact") } },
        { text: qsTr("New community"), icon: "communities", run: () => { Ui.go("communities"); Ui.push("newCommunity") } },
        { text: qsTr("New call"), icon: "call-add", run: () => Ui.dialog("newCall") },
        { text: qsTr("Join with a link"), icon: "call-link", run: () => Ui.dialog("joinCall") },
        { text: qsTr("New list"), icon: "list", run: () => Ui.dialog("list") },
        { text: qsTr("Mark all as read"), icon: "mail-read", run: () => Ui.dialog("markAllRead") },
        { text: qsTr("Starred messages"), icon: "star", run: () => { Ui.go("chats"); Ui.push("starred") } },
        { text: qsTr("Reminders"), icon: "alarm", run: () => Ui.showKept("reminders") },
        { text: qsTr("Unanswered chats"), icon: "undo", run: () => { Ui.go("chats"); Ui.set("filter", "unanswered") } },
        { text: qsTr("Archived"), icon: "archive", run: () => { Ui.go("chats"); Ui.push("archived") } },
        { text: qsTr("Chats"), icon: "chats", run: () => Ui.go("chats") },
        { text: qsTr("Calls"), icon: "call", run: () => Ui.go("calls") },
        { text: qsTr("Status"), icon: "status", run: () => Ui.go("status") },
        { text: qsTr("Channels"), icon: "channels", run: () => Ui.go("channels") },
        { text: qsTr("Communities"), icon: "communities", run: () => Ui.go("communities") },
        { text: qsTr("Media"), icon: "image", run: () => Ui.go("media") },
        { text: Ui.more.quiet ? qsTr("Turn off do not disturb") : qsTr("Do not disturb"), icon: "do-not-disturb", run: () => Ui.set("quiet_until", Ui.more.quiet ? 0 : -1) },
        { text: Theme.dark ? qsTr("Light theme") : qsTr("Dark theme"), icon: "tune", run: () => Ui.set("theme", Theme.dark ? "light" : "dark") },
        { text: qsTr("Chat theme"), icon: "palette", run: () => Ui.dialog("chatTheme") },
        { text: qsTr("Keyboard shortcuts"), icon: "keyboard", run: () => Ui.dialog("shortcuts") },
        { text: qsTr("Select messages"), icon: "select", when: () => !!chat, run: () => { Ui.selecting = true } },
        { text: qsTr("Remind me of this chat"), icon: "alarm", when: () => !!chat, run: () => Ui.dialog("reminder", { id: "", chat: chat.id, at: chat.come_back ? chat.come_back.at : 0 }) },
        { text: qsTr("Tell me when online"), icon: "eye", when: () => !!chat && !!chat.awaitable && !chat.awaited, run: () => onChat({ do: "tell_online", on: true }) },
        { text: qsTr("Disappearing messages"), icon: "timer", when: () => !!chat && !chat.channel, run: () => Ui.dialog("disappearing", { chat: chat.id, seconds: chat.disappearing || 0 }) },
        { text: qsTr("Voice call"), icon: "call", when: () => !!chat && !chat.channel && !chat.me && !chat.closed, run: () => Ui.call(chat.id, chat.title, !!chat.group, false) },
        { text: qsTr("Video call"), icon: "video", when: () => !!chat && !chat.channel && !chat.me && !chat.closed, run: () => Ui.call(chat.id, chat.title, !!chat.group, true) }
    ]
    readonly property var all: list.concat(Ui.otherAccounts.map(account => ({ text: qsTr("Switch to %1").arg(Ui.accountName(account)), icon: "person", run: () => Ui.showAccount(account.id) })))
    Component.onCompleted: Ui.commands = all
    onAllChanged: Ui.commands = all

    // The number stays the same, whatever the list says about its words
    Instantiator {
        model: commands.list.length
        Shortcut {
            required property int index
            readonly property var entry: commands.list[index]
            sequences: entry.keys && !entry.elsewhere ? entry.keys : []
            enabled: commands.active && (!entry.when || entry.when())
            onActivated: entry.run()
        }
    }
    Instantiator {
        model: 9
        Shortcut {
            required property int index
            sequence: "Ctrl+" + (index + 1)
            enabled: commands.active && !!commands.sidebar
            onActivated: commands.sidebar.openAt(index + 1)
        }
    }
}
