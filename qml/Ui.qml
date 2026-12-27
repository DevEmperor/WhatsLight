pragma Singleton
import QtQuick
import WhatsLight

// What the parts of the window tell each other: the page on the left, the message somebody answers to, selected
// messages, menus, dialogs and short notices
QtObject {
    id: ui

    // The one with the chats. A dialog for files has to be told that it belongs to it, or the desktop puts it anywhere
    property var window: null

    // Page of the navigation bar, and what is opened on top of it: [{page, …}]
    property string page: "chats"
    property var stack: []
    readonly property var top: stack.length ? stack[stack.length - 1] : null

    readonly property var chat: Core.state.chat
    readonly property var settings: Core.state.settings
    // Lists, scheduled messages, limits and other things that belong to the account
    readonly property var more: Core.state.more || ({ lists: [], scheduled: [], failed: [], mutedStatus: [], limits: {}, audience: {} })
    // Names of days and months in the language of the app, clock with 24 hours
    readonly property var locale: Qt.locale("en_GB")
    // Contact info, search or message info on the right: "", "info", "search", "receipts"
    property string drawer: ""
    // The drawer hides the chat, since the window is too narrow for both
    property bool drawerCovers: false

    // What the core said about the message in the message info
    property var receipts: null

    // Number of open menus and dialogs
    property int covers: 0
    // Pages that show their round button, see PageButton
    property int pageButtons: 0

    // {id, author, colour, text, symbol, thumbnail, chat: the group it comes from, if that is another chat}
    property var reply: null
    property string editing: ""

    property bool selecting: false
    property var selected: ({})
    readonly property int selectedCount: Object.keys(selected).length

    // Several chats of the list at once, their rows by id
    property bool picking: false
    property var picked: ({})

    // Video in the corner of the window: {path, message, title, position}
    property var corner: null
    // Where the next video in the viewer starts, in milliseconds
    property real resumeAt: 0
    // Of all videos, 0 to 1
    property real volume: 1

    // All accounts on this computer, and the others besides the one that is shown
    readonly property var accounts: Core.state.accounts ? Core.state.accounts.list : []
    readonly property var otherAccounts: accounts.filter(account => !account.shown)

    // Row of the message under the pointer
    property var pointed: null
    // What Commands.qml knows, for the command palette and the list of shortcuts
    property var commands: []

    // A message that lights up for a moment after a jump
    property string highlighted: ""

    signal menuRequested(var entries, point at, var header)
    signal dialogRequested(string name, var data)
    signal toastRequested(string text, bool error)
    // A notice with a button
    signal offerRequested(string text, string label, var run)
    signal composerFocusRequested()
    signal insertRequested(string text)
    signal filesRequested(var paths, bool documents)
    signal viewerRequested(string message)
    signal personRequested(string id, string title)
    signal statusRequested(var person)

    readonly property Timer highlightTimer: Timer {
        interval: 1600
        onTriggered: ui.highlighted = ""
    }

    function send(request) { Core.send(request) }
    function set(key, value) { Core.send({ do: "set", key: key, value: value }) }

    // Theme and wallpaper of a chat, or of all without one. A theme of its own comes with its own wallpaper.
    function lookOf(chat) {
        if (!settings)
            return { theme: "default", wallpaper: "default", own: false }
        const look = chat && settings.looks[chat] || ({})
        return {
            theme: look.theme || settings.chat_theme,
            wallpaper: look.wallpaper || (look.theme ? "default" : settings.wallpaper),
            own: !!look.theme || !!look.wallpaper
        }
    }

    function go(name) {
        stopPicking()
        if (stack.some(entry => entry.page === "locked"))
            Core.send({ do: "hide_locked" })
        stack = []
        page = name
        Core.send({ do: "page", name: name })
    }
    function push(name, data) {
        stack = stack.concat([Object.assign({ page: name }, data || {})])
        if (["starred", "archived", "locked"].includes(name))
            Core.send({ do: "page", name: name })
    }
    function pop() {
        const left = stack[stack.length - 1]
        stopPicking()
        stack = stack.slice(0, -1)
        // Leaving the locked chats locks them again
        if (left && left.page === "locked")
            Core.send({ do: "hide_locked" })
        if (left && ["starred", "archived", "locked"].includes(left.page))
            Core.send({ do: "page", name: page })
    }

    function pick(row) {
        const next = Object.assign({}, picked)
        if (next[row.id])
            delete next[row.id]
        else if (row.kind === "chat")
            next[row.id] = row
        picked = next
    }
    function stopPicking() {
        picking = false
        picked = ({})
    }
    // Without a code nobody could open it again on this computer
    function lockChat(id) {
        const lock = () => Core.send({ do: "lock_chat", chat: id, on: true })
        settings.chat_lock ? lock() : dialog("code", { kind: "chat_lock", done: lock })
    }

    // Files dropped onto a chat of the list wait until it is open
    property var waiting: null
    function openWith(id, paths) {
        waiting = { chat: id, paths: paths }
        openChat(id)
        deliver()
    }
    function deliver() {
        if (!waiting || !chat || chat.id !== waiting.chat)
            return
        const paths = waiting.paths
        waiting = null
        // Not before the whole window knows the new chat
        Qt.callLater(() => filesRequested(paths, false))
    }
    onChatChanged: {
        deliver()
        if (chat && awaited && awaited.chat === chat.id) {
            const next = awaited
            // The composer forgets the answer of the chat before
            Qt.callLater(() => answerIn(next.chat, next.reply))
        }
    }

    // An answer to something outside the open chat waits until its chat is there
    property var awaited: null
    function answerIn(id, message) {
        if (!chat || chat.id !== id) {
            awaited = { chat: id, reply: message }
            // A message of a group that gets its answer in private is not in this chat
            return openChat(id, message.chat ? undefined : message.id)
        }
        awaited = null
        editing = ""
        reply = message
        composerFocusRequested()
    }

    // With an account it is a chat of that one, which is shown then
    function openChat(id, message, account) {
        // In a narrow window the details would hide the chat somebody wants to see
        if (drawerCovers)
            closeDrawer()
        const request = { do: "open_chat", chat: id }
        if (message)
            request.message = message
        if (account)
            request.account = account
        Core.send(request)
    }

    // Another account is shown, so nothing of the one before may stay
    function reset() {
        page = "chats"
        stack = []
        drawer = ""
        receipts = null
        reply = null
        editing = ""
        stopSelecting()
        stopPicking()
        corner = null
        pointed = null
        highlighted = ""
        waiting = null
        awaited = null
        commands = []
    }
    function accountName(account) { return account.name || account.phone || qsTr("New account") }
    function showAccount(id) { Core.send({ do: "show_account", account: id }) }
    function accountEntries(account) {
        const entries = []
        if (!account.shown)
            entries.push({ icon: "chats", text: qsTr("Open"), run: () => showAccount(account.id) })
        entries.push({ icon: account.muted ? "notifications" : "mute", text: account.muted ? qsTr("Unmute account") : qsTr("Mute account"),
                       run: () => Core.send({ do: "mute_account", account: account.id, on: !account.muted }) })
        entries.push({ separator: true })
        entries.push(account.linked ? { icon: "logout", text: qsTr("Log out"), danger: true, run: () => dialog("unlink", { account: account }) }
                                    : { icon: "delete", text: qsTr("Remove"), danger: true, run: () => Core.send({ do: "remove_account", account: account.id }) })
        return entries
    }
    function closeChat() {
        drawer = ""
        Core.send({ do: "close_info" })
        Core.send({ do: "close_chat" })
    }
    function showInfo(id) {
        Core.send({ do: "info", chat: id })
        drawer = "info"
    }
    function closeDrawer() {
        if (drawer === "info")
            Core.send({ do: "close_info" })
        if (drawer === "search")
            Core.send({ do: "search_chat", text: "" })
        if (drawer === "receipts")
            Core.send({ do: "receipts", message: "" })
        drawer = ""
        composerFocusRequested()
    }

    function menu(entries, item, x, y, header) {
        menuRequested(entries, item.mapToItem(null, x, y), header || null)
    }
    // A group rings for everybody in it, so that asks first
    function call(chat, title, group, video) {
        if (group)
            dialog("callAgain", { chat: chat, title: title, group: true, video: video })
        else
            Core.send({ do: "call", chat: chat, video: video })
    }
    function askGifKey() {
        dialog("input", {
            title: qsTr("KLIPY key"), text: settings.klipy_key, hint: qsTr("Key"), empty: true,
            note: qsTr("KLIPY finds the GIFs. A key is free: sign up at partner.klipy.com and create one under API Keys."),
            run: text => { set("klipy_key", text.trim()); Core.send({ do: "search_gifs", query: "" }) }
        })
    }
    function dialog(name, data) { dialogRequested(name, data || {}) }
    function toast(text, error) { toastRequested(text, error || false) }
    function offer(text, label, run) { offerRequested(text, label, run) }

    function highlight(message) {
        highlighted = message
        highlightTimer.restart()
    }

    function answer(message) {
        editing = ""
        reply = {
            id: message.messageId,
            author: message.outgoing ? qsTr("You") : (message.author || (chat ? chat.title : "")),
            colour: message.authorColor,
            text: describe(message),
            thumbnail: message.thumbnail
        }
        composerFocusRequested()
    }
    function describe(message) {
        return message.text || kindName(message)
    }
    // What stands before the text of a message in a list, by its name in core/src/chats.rs
    function symbolIcon(name) {
        switch (name) {
        case "photo": return "camera-filled"
        case "video":
        case "videocall":
        case "videocall-missed": return "video-filled"
        case "call":
        case "call-missed": return "call-filled"
        case "mic": return "mic-filled"
        case "document": return "document-filled"
        case "location": return "location-filled"
        case "person": return "person-filled"
        case "poll": return "poll-filled"
        case "gif":
        case "headphones":
        case "sticker":
        case "deleted":
        case "view-once":
        case "phone":
        case "timer": return name
        }
        return ""
    }
    function kindName(message) {
        switch (message.kind) {
        case MessageKind.Image: return qsTr("Photo")
        case MessageKind.Album: return qsTr("Photos")
        case MessageKind.Video: return qsTr("Video")
        case MessageKind.VideoNote: return qsTr("Video message")
        case MessageKind.Gif: return qsTr("GIF")
        case MessageKind.Voice: return qsTr("Voice message")
        case MessageKind.Audio: return qsTr("Audio")
        case MessageKind.Document: return message.extra.name || qsTr("Document")
        case MessageKind.Sticker: return qsTr("Sticker")
        case MessageKind.Location: return qsTr("Location")
        case MessageKind.Contact: return qsTr("Contact")
        case MessageKind.Poll: return message.extra.question || qsTr("Poll")
        case MessageKind.Event: return message.extra.name || qsTr("Event")
        case MessageKind.Invite: return qsTr("Group invite")
        case MessageKind.Offer: return message.extra.name || message.extra.title || qsTr("Product")
        default: return qsTr("Message")
        }
    }

    // A message the way a screen reader says it
    function spoken(message) {
        const parts = [message.outgoing ? qsTr("You") : message.author || (chat ? chat.title : "")]
        if (message.quoteId)
            parts.push(qsTr("in reply to %1").arg(message.quoteAuthor))
        if (message.extra.odd)
            parts.push(message.extra.odd.count === 1 ? qsTr("Suspicious link") : qsTr("%1 suspicious links").arg(message.extra.odd.count))
        parts.push(describe(message))
        if (message.duration)
            parts.push(clock(message.duration))
        parts.push(message.time)
        if (message.edited)
            parts.push(qsTr("Edited"))
        if (message.outgoing)
            parts.push({ [MessageStatus.Pending]: qsTr("Waiting"), [MessageStatus.Sent]: qsTr("Sent"), [MessageStatus.Delivered]: qsTr("Delivered"),
                         [MessageStatus.Read]: qsTr("Read"), [MessageStatus.Failed]: qsTr("Not sent") }[message.status])
        if (message.reactions)
            parts.push(message.reactions)
        return parts.filter(part => part).join(", ")
    }

    // A click on a link in a text. Numbers, mail addresses and dates offer a choice.
    function openLink(link, item, x, y) {
        if (link.startsWith("tel:")) {
            const number = link.slice(4)
            return menu([
                { icon: "chats", text: qsTr("Message %1").arg(number), run: () => Core.send({ do: "open_link", link: link }) },
                { icon: "person-add", text: qsTr("Add to contacts"), run: () => push("newContact", { phone: number }) },
                { icon: "copy", text: qsTr("Copy phone number"), run: () => { Desktop.copy(number); toast(qsTr("Phone number copied")) } }
            ], item, x, y)
        }
        if (link.startsWith("mailto:"))
            return menu([
                { icon: "send", text: qsTr("Write mail"), run: () => Core.send({ do: "open_link", link: link }) },
                { icon: "copy", text: qsTr("Copy address"), run: () => { Desktop.copy(link.slice(7)); toast(qsTr("Address copied")) } }
            ], item, x, y)
        if (link.startsWith("date:")) {
            const moment = Number(link.slice(5))
            const words = new Date(moment * 1000).toLocaleString(locale, "ddd, d MMMM yyyy, HH:mm")
            return menu([
                { icon: "calendar", text: qsTr("Create event"), run: () => dialog("newEvent", { start: moment }) },
                { icon: "copy", text: qsTr("Copy date"), run: () => { Desktop.copy(words); toast(qsTr("Date copied")) } }
            ], item, x, y)
        }
        Core.send({ do: "open_link", link: link })
    }

    // The first time it needs a model, which is only downloaded after asking
    function transcribe(id) {
        Core.send({ do: "transcribe", message: id })
        if (!Core.state.speech.ready)
            dialog("speech", { waiting: true })
    }

    function select(id) {
        const next = Object.assign({}, selected)
        if (next[id])
            delete next[id]
        else
            next[id] = true
        selected = next
        selecting = true
    }
    function stopSelecting() {
        selecting = false
        selected = ({})
    }

    // WhatsApp numbers the fonts of a text status. These come close and are on every computer
    function statusFont(number) {
        switch (number) {
        case 2: return { family: "cursive", bold: false }
        case 6: case 9: return { family: Qt.application.font.family, bold: true }
        case 7: case 8: return { family: "serif", bold: false }
        case 10: return { family: "monospace", bold: true }
        }
        return { family: Qt.application.font.family, bold: false }
    }
    function clock(seconds) {
        const hours = Math.floor(seconds / 3600)
        const minutes = Math.floor(seconds / 60) % 60
        const rest = String(Math.floor(seconds) % 60).padStart(2, "0")
        return hours ? hours + ":" + String(minutes).padStart(2, "0") + ":" + rest : minutes + ":" + rest
    }

    // Styled text with its addresses as links
    function linked(text) {
        const safe = part => part.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/\n/g, "<br>")
        return text.split(/(https?:\/\/[^\s<>"]*[^\s<>".,;:!?)])/).map((part, at) => at % 2 ? "<a href=\"" + part.replace(/&/g, "&amp;") + "\">" + safe(part) + "</a>" : safe(part)).join("")
    }

    // Styled text with the words of a search in green, found: [[start, length]]
    function marked(text, found) {
        const safe = part => part.replace(/&/g, "&amp;").replace(/</g, "&lt;")
        let result = ""
        let at = 0
        for (const [start, length] of found) {
            result += safe(text.slice(at, start)) + "<b><font color='" + Theme.link + "'>"
                    + safe(text.slice(start, start + length)) + "</font></b>"
            at = start + length
        }
        return result + safe(text.slice(at))
    }

    // The menu of a chat, in the list and in its header
    function chatEntries(row, open) {
        const id = row.id
        const send = request => () => Core.send(Object.assign({ chat: id }, request))
        const entries = []
        if (open) {
            entries.push({ icon: "info", text: row.group ? qsTr("Group info") : row.channel ? qsTr("Channel info") : qsTr("Contact info"), run: () => showInfo(id) })
            entries.push({ icon: "search", text: qsTr("Search"), run: () => { drawer = "search" } })
            entries.push({ icon: "select", text: qsTr("Select messages"), run: () => { selecting = true } })
        } else {
            entries.push(row.archived ? { icon: "unarchive", text: qsTr("Unarchive chat"), run: send({ do: "archive", on: false }) }
                                      : { icon: "archive", text: qsTr("Archive chat"), run: send({ do: "archive", on: true }) })
        }
        entries.push(row.muted ? { icon: "notifications", text: qsTr("Unmute notifications"), run: send({ do: "mute" }) }
                               : { icon: "mute", text: qsTr("Mute notifications"), run: () => dialog("mute", { chat: id, title: row.title }) })
        if (!open) {
            entries.push(row.pinned ? { icon: "pin", text: qsTr("Unpin chat"), run: send({ do: "pin", on: false }) }
                                    : { icon: "pin", text: qsTr("Pin chat"), run: send({ do: "pin", on: true }) })
            entries.push(row.unread > 0 || row.marked ? { icon: "mail-read", text: qsTr("Mark as read"), run: send({ do: "mark_read" }) }
                                                      : { icon: "mail-unread", text: qsTr("Mark as unread"), run: send({ do: "mark_unread" }) })
        } else if (!row.channel) {
            entries.push({ icon: "timer", text: qsTr("Disappearing messages"), run: () => dialog("disappearing", { chat: id, seconds: row.disappearing || 0 }) })
        }
        if (!row.channel)
            entries.push(row.favorite ? { icon: "heart-filled", text: qsTr("Remove from favorites"), run: send({ do: "favorite", on: false }) }
                                      : { icon: "heart", text: qsTr("Add to favorites"), run: send({ do: "favorite", on: true }) })
        if (!row.channel) {
            entries.push({ icon: "list", text: qsTr("Add to lists"), run: () => dialog("lists", { chats: [id], title: row.title }) })
            entries.push(row.locked ? { icon: "lock", text: qsTr("Unlock chat"), run: send({ do: "lock_chat", on: false }) }
                                    : { icon: "lock", text: qsTr("Lock chat"), run: () => lockChat(id) })
        }
        if (open)
            entries.push({ icon: "close", text: qsTr("Close chat"), run: closeChat })
        else
            entries.push({ icon: "select", text: qsTr("Select chats"), run: () => { picking = true; pick(row) } })
        entries.push({ separator: true })
        if (!row.me && !row.channel)
            entries.push({ icon: "report", text: qsTr("Report"), run: () => dialog("report", { chat: id, title: row.title, group: row.group }) })
        if (!row.group && !row.channel && !row.me)
            entries.push(row.blocked ? { icon: "block", text: qsTr("Unblock"), run: send({ do: "block", on: false }) }
                                     : { icon: "block", text: qsTr("Block"), run: () => dialog("block", { chat: id, title: row.title }) })
        entries.push({ icon: "clear-chat", text: qsTr("Clear chat"), run: () => dialog("clear", { chat: id, title: row.title, group: row.group }) })
        if (row.runs)
            entries.push({ icon: "delete", text: qsTr("Delete channel"), danger: true, run: () => dialog("deleteChannel", { chat: id, title: row.title }) })
        else if (row.leavable)
            entries.push({ icon: "logout", text: row.channel ? qsTr("Unfollow") : qsTr("Exit group"), danger: true, run: () => dialog("leave", { chat: id, title: row.title, channel: row.channel }) })
        else
            entries.push({ icon: "delete", text: row.group ? qsTr("Delete group") : qsTr("Delete chat"), danger: true, run: () => dialog("deleteChat", { chat: id, title: row.title, group: row.group }) })
        return entries
    }
}
