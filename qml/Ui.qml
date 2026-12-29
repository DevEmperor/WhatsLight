pragma Singleton
import QtQuick
import WhatsLight

// What the parts of the window tell each other: the page on the left, the message somebody answers to, selected
// messages, menus, dialogs and short notices
QtObject {
    id: ui

    // The one with the chats. A dialog for files has to be told that it belongs to it, or the desktop puts it anywhere
    property var window: null
    // This is the window of a single chat, see ChatWindow.qml. Pages and the list are in the other one
    readonly property bool single: Core.pane > 0
    property string ownAccount: ""
    readonly property string account: single ? ownAccount : Core.state.accounts ? Core.state.accounts.shown : ""

    // Page of the navigation bar, and what is opened on top of it: [{page, …}]
    property string page: "chats"
    property var stack: []
    readonly property var top: stack.length ? stack[stack.length - 1] : null

    readonly property var chat: Core.state.chat
    // What the drawer says about one message does not belong to another chat
    readonly property string chatId: chat ? chat.id : ""
    onChatIdChanged: if (drawer === "votes" || drawer === "receipts") closeDrawer()
    readonly property var settings: Core.state.settings
    // Lists, scheduled messages, limits and other things that belong to the account
    readonly property var more: Core.state.more || ({ lists: [], scheduled: [], failed: [], mutedStatus: [], limits: {}, audience: {} })
    // Names of days and months in the language of the app, clock with 24 hours
    readonly property var locale: Qt.locale(Desktop.language === "en" ? "en_GB" : Desktop.language.replace("-", "_"))
    // Contact info, search, message info or the votes of a poll on the right: "", "info", "search", "receipts", "votes"
    property string drawer: ""
    // In a narrow window the chat list hides by itself. Somebody can bring it back, until the window is wide again
    readonly property int chatRoom: 440
    property bool cramped: false
    property bool listWanted: false
    onCrampedChanged: listWanted = false
    readonly property bool listHidden: cramped ? !listWanted : !!settings && settings.list_hidden
    function showList(on) {
        if (cramped)
            listWanted = on
        else
            set("list_hidden", !on)
    }
    // In an even narrower one a page takes all the room, until somebody wants to see a chat
    property bool pageCovers: false
    signal uncovered()
    function uncover() {
        if (!pageCovers)
            return
        if (page !== "chats" || top)
            go("chats")
        listWanted = false
        uncovered()
    }

    onDrawerChanged: if (drawer) uncover()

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
    // Somebody writes in a chat they only looked into. The others hear of it with the answer.
    property bool answersPeek: false
    readonly property bool peeking: !!chat && !!chat.peeking && !answersPeek
    // Changes with every chat somebody begins or ends to look into
    readonly property string peeked: chat && chat.peeking ? chat.id : ""
    onPeekedChanged: answersPeek = false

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
    // See Flyout.qml
    signal flyoutRequested(string kind, var data, rect at, bool covering)
    signal toastRequested(string text, bool error)
    // A notice with a button
    signal offerRequested(string text, string label, var run)
    signal composerFocusRequested()
    signal insertRequested(string text)
    signal filesRequested(var paths, bool documents)
    signal viewerRequested(string message)
    signal personRequested(string id, string title)
    // The pictures somebody had before, one of them to begin with
    signal portraitsRequested(string id, string title, var list, int first)
    // Asks for a day to go to in the open chat, beside an item. Begins with the day of that moment, 0 for today
    signal dayRequested(real day, var from)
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

    // Something from another window, with the chat it is about
    function take(chat, what, data) {
        switch (what) {
        case "answer": answerIn(chat, data); break
        case "files": openWith(chat, data.paths); break
        case "go": go(data.name); break
        case "push": push(data.name, data.data); break
        case "kept": showKept(data.kind); break
        }
    }
    function go(name) {
        if (single)
            return Desktop.handOver(account, "", "go", { name: name })
        stopPicking()
        if (stack.some(entry => entry.page === "locked"))
            Core.send({ do: "hide_locked" })
        stack = []
        page = name
        Core.send({ do: "page", name: name })
    }
    function push(name, data) {
        if (single)
            return Desktop.handOver(account, "", "push", { name: name, data: data || {} })
        stack = stack.concat([Object.assign({ page: name }, data || {})])
        if (["starred", "archived", "locked"].includes(name))
            Core.send({ do: "page", name: name })
    }
    // Messages somebody keeps: "" for the starred ones, "reminders", or the id of a tag
    function showKept(kind) {
        if (single)
            return Desktop.handOver(account, "", "kept", { kind: kind })
        if (!top || top.page !== "starred") {
            page = "chats"
            push("starred")
        }
        Core.send({ do: "show_kept", kind: kind })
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

    // The chat is open in another window, or would be opened there
    function elsewhere(id) { return !(chat && chat.id === id) && (single || Desktop.hasWindow(account, id)) }
    function openWindow(id) { Core.send({ do: "own_window", chat: id }) }

    // Files dropped onto a chat of the list wait until it is open
    property var waiting: null
    function openWith(id, paths) {
        if (elsewhere(id))
            return Desktop.handOver(account, id, "files", { paths: paths })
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
        // What stood beside it goes with it
        if (!chat)
            drawer = ""
    }

    // An answer to something outside the open chat waits until its chat is there
    property var awaited: null
    function answerIn(id, message) {
        if (elsewhere(id))
            return Desktop.handOver(account, id, "answer", message)
        if (!chat || chat.id !== id) {
            awaited = { chat: id, reply: message }
            // A message of a group that gets its answer in private is not in this chat
            return openChat(id, message.chat ? undefined : message.id)
        }
        awaited = null
        write()
        editing = ""
        reply = message
        composerFocusRequested()
    }

    // With an account it is a chat of that one, which is shown then
    function openChat(id, message, account) {
        // In a narrow window the details would hide the chat somebody wants to see
        if (drawerCovers)
            closeDrawer()
        uncover()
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
        if (drawer === "votes")
            Core.send({ do: "votes", message: "" })
        drawer = ""
        composerFocusRequested()
    }

    function menu(entries, item, x, y, header) {
        menuRequested(entries, item.mapToItem(null, x, y), header || null)
    }
    // Somebody clicked on the sticker of a message. The core has to look where it is kept, then the menu comes there
    property point stickerAt
    function aboutSticker(message, item, x, y) {
        stickerAt = item.mapToItem(null, x, y)
        Core.send({ do: "about_sticker", message: message })
    }
    function stickerMenu(sticker) {
        const entries = [sticker.favorite ? { icon: "star-off", text: qsTr("Remove from favorites"), run: () => { Core.send({ do: "favorite_sticker", path: sticker.favorite, on: false }); toast(qsTr("Sticker removed from favorites")) } }
                                          : { icon: "star", text: qsTr("Add to favorites"), run: () => Core.send({ do: "favorite_sticker_of", message: sticker.message }) }]
        for (const pack of sticker.packs)
            entries.push({ icon: pack.inside ? "check" : "add", text: (pack.inside ? qsTr("Remove from “%1”") : qsTr("Add to “%1”")).arg(pack.name),
                           run: () => { Core.send({ do: "file_sticker", pack: pack.dir, path: pack.inside || sticker.path, on: !pack.inside }); toast((pack.inside ? qsTr("Sticker removed from “%1”") : qsTr("Sticker added to “%1”")).arg(pack.name)) } })
        entries.push({ icon: "add", text: qsTr("New pack with this sticker"), run: () => dialog("input", { title: qsTr("New sticker pack"), hint: qsTr("Name"), run: name => { Core.send({ do: "create_pack", name: name.trim(), with: sticker.path }); toast(qsTr("Sticker added to “%1”").arg(name.trim())) } }) })
        menuRequested(entries, stickerAt, null)
    }
    // Silence for an "hour", until "tomorrow" or for "always". Without one it ends. Tomorrow begins at eight.
    function quiet(length) {
        const day = new Date()
        const seconds = date => Math.floor(date.getTime() / 1000)
        set("quiet_until", length === "hour" ? seconds(day) + 3600 : length === "always" ? -1
                         : length === "tomorrow" ? seconds(new Date(day.getFullYear(), day.getMonth(), day.getDate() + 1, 8)) : 0)
    }
    // All emoji next to something, or in its place
    function pickEmoji(item, run, covering) {
        flyoutRequested("emoji", { run: run }, item.mapToItem(null, 0, 0, item.width, item.height), !!covering)
    }
    // The core knows who reacted, and answers with an event
    property rect reactedAt
    // Where the list of them stood that the press of this click has closed. That click is not to open it again
    property var folding: null
    function whoReacted(message, item) {
        const at = item.mapToItem(null, 0, 0, item.width, item.height)
        if (folding && folding.x === at.x && folding.y === at.y)
            return
        reactedAt = at
        Core.send({ do: "reactions", message: message })
    }
    // When somebody usually wants to be reminded: [{text, at}]
    function moments() {
        const now = new Date()
        const at = (days, hour) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour).getTime() / 1000
        const list = [{ text: qsTr("In an hour"), at: Math.floor(now.getTime() / 1000) + 3600 }]
        // After midnight the next morning is still the one of this day
        const night = now.getHours() < 5
        if (night)
            list.push({ text: qsTr("This morning"), at: at(0, 9) })
        if (now.getHours() < 17)
            list.push({ text: qsTr("This evening"), at: at(0, 18) })
        if (!night)
            list.push({ text: qsTr("Tomorrow morning"), at: at(1, 9) })
        // On a Sunday that is tomorrow
        const monday = (8 - now.getDay()) % 7 || 7
        if (monday > 1)
            list.push({ text: qsTr("Next week"), at: at(monday, 9) })
        return list
    }
    function remind(id, chat, at) { Core.send({ do: "remind", message: id, chat: chat, at: at }) }
    // Offers moments at a point of the window. reminder: the one the message has, {at, time, due}. Without an id it is
    // about the whole chat
    function remindMenu(id, chat, reminder, point) {
        const today = new Date().toDateString()
        const entries = [{ heading: true, text: reminder ? qsTr("Reminder: %1").arg(reminder.time) : qsTr("Remind me") }]
        if (reminder)
            entries.push({ icon: "check", text: reminder.due ? qsTr("Done") : qsTr("Remove reminder"), run: () => remind(id, chat, 0) })
        for (const moment of moments()) {
            const day = new Date(moment.at * 1000)
            entries.push({ icon: "alarm", text: moment.text, note: day.toLocaleString(locale, day.toDateString() === today ? "HH:mm" : qsTr("ddd HH:mm", "date format")), run: () => remind(id, chat, moment.at) })
        }
        entries.push({ icon: "calendar", text: qsTr("Pick a time"), run: () => dialog("reminder", { id: id, chat: chat, at: reminder ? reminder.at : 0 }) })
        menuRequested(entries, point, null)
    }
    // Tags for messages: [{id, marks: [id of a tag]}]
    function tagMenu(messages, point, done) {
        const all = Core.state.keep ? Core.state.keep.marks : []
        const ids = messages.map(message => message.id)
        const add = () => dialog("tag", { messages: ids })
        const entries = [{ heading: true, text: qsTr("Tag") }]
        for (const mark of all) {
            const on = messages.every(message => message.marks.includes(mark.id))
            entries.push({ icon: "tag", colour: mark.colour, text: mark.name, on: on, run: () => { Core.send({ do: "mark_messages", id: mark.id, messages: ids, on: !on }); if (done) done() } })
        }
        if (all.length)
            entries.push({ separator: true })
        entries.push({ icon: "add", text: qsTr("New tag"), run: () => { add(); if (done) done() } })
        all.length ? menuRequested(entries, point, null) : entries[entries.length - 1].run()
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

    // Of a channel. `count` is the short number, such as "1.2K"
    function followers(channel) {
        const number = channel.followers || 0
        return qsTr("%n followers", "1 follower", number).replace(number, channel.count || number)
    }

    function highlight(message) {
        highlighted = message
        highlightTimer.restart()
    }

    // The field to write in comes back in a chat that is only looked at
    function write() {
        if (chat && chat.peeking)
            answersPeek = true
    }
    function answer(message) {
        write()
        editing = ""
        reply = {
            id: message.messageId,
            author: message.outgoing ? qsTr("You") : (message.author || (chat ? chat.title : "")),
            colour: message.authorColor,
            text: summary(message),
            symbol: symbolOf(message),
            thumbnail: message.thumbnail
        }
        composerFocusRequested()
    }
    // A message in one line. A recording says how long it is, and how it begins once it was turned into text
    function summary(message) {
        const plays = [MessageKind.Voice, MessageKind.Audio, MessageKind.Video, MessageKind.VideoNote].includes(message.kind)
        const length = plays && message.duration ? clock(message.duration) : ""
        const said = message.kind === MessageKind.Voice ? message.extra.transcript || "" : ""
        if (message.text)
            return message.text
        return (said && length ? [length, said] : [kindName(message), length, said]).filter(part => part).join(" · ")
    }
    // The name of its symbol, see symbolIcon
    function symbolOf(message) {
        switch (message.kind) {
        case MessageKind.Image:
        case MessageKind.Album: return "photo"
        case MessageKind.Video:
        case MessageKind.VideoNote: return "video"
        case MessageKind.Gif: return "gif"
        case MessageKind.Voice: return "mic"
        case MessageKind.Audio: return "headphones"
        case MessageKind.Document: return "document"
        case MessageKind.Sticker: return "sticker"
        case MessageKind.Location: return "location"
        case MessageKind.Contact: return "person"
        case MessageKind.Poll: return "poll"
        }
        return ""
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
            parts.push(message.extra.odd.only ? qsTr("Suspicious link") : qsTr("%n suspicious links", "1 suspicious link", message.extra.odd.count))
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
            const words = new Date(moment * 1000).toLocaleString(locale, qsTr("ddd, d MMMM yyyy, HH:mm", "date format"))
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

    // The menu of a chat, in the list and in its header. point: where it opens in the window, another one follows there
    function chatEntries(row, open, point) {
        const id = row.id
        const send = request => () => Core.send(Object.assign({ chat: id }, request))
        const entries = []
        if (open) {
            entries.push({ icon: "info", text: row.group ? qsTr("Group info") : row.channel ? qsTr("Channel info") : qsTr("Contact info"), run: () => showInfo(id) })
            entries.push({ icon: "search", text: qsTr("Search"), run: () => { drawer = "search" } })
            entries.push({ icon: "calendar", text: qsTr("Go to a date"), run: () => dayRequested(0, null) })
            entries.push({ icon: "select", text: qsTr("Select messages"), run: () => { selecting = true } })
        } else {
            entries.push(row.archived ? { icon: "unarchive", text: qsTr("Unarchive chat"), run: send({ do: "archive", on: false }) }
                                      : { icon: "archive", text: qsTr("Archive chat"), run: send({ do: "archive", on: true }) })
        }
        // A locked one would stay in sight there when the others are hidden again
        if (!single && !row.locked)
            entries.push({ icon: "open-in-new", text: row.apart ? qsTr("Show its window") : qsTr("Open in own window"), run: () => openWindow(id) })
        entries.push(row.muted ? { icon: "notifications", text: qsTr("Unmute notifications"), run: send({ do: "mute" }) }
                               : { icon: "mute", text: qsTr("Mute notifications"), run: () => dialog("mute", { chat: id, title: row.title }) })
        if (!open) {
            entries.push(row.pinned ? { icon: "pin", text: qsTr("Unpin chat"), run: send({ do: "pin", on: false }) }
                                    : { icon: "pin", text: qsTr("Pin chat"), run: send({ do: "pin", on: true }) })
            if (row.unread > 0 && !row.channel)
                entries.push({ icon: "eye-off", text: qsTr("Read without receipt"), run: send({ do: "peek" }) })
            entries.push(row.unread > 0 || row.marked ? { icon: "mail-read", text: qsTr("Mark as read"), run: send({ do: "mark_read" }) }
                                                      : { icon: "mail-unread", text: qsTr("Mark as unread"), run: send({ do: "mark_unread" }) })
        } else if (!row.channel) {
            entries.push({ icon: "mail-unread", text: qsTr("Mark as unread"), run: send({ do: "mark_unread" }) })
            entries.push({ icon: "timer", text: qsTr("Disappearing messages"), run: () => dialog("disappearing", { chat: id, seconds: row.disappearing || 0 }) })
        }
        entries.push({ icon: "alarm", text: row.come_back ? qsTr("Reminder") : qsTr("Remind me"), run: () => remindMenu("", id, row.come_back, point) })
        if (row.untold)
            entries.push({ icon: "eye", text: qsTr("Send read receipt"), run: send({ do: "tell_read" }) })
        if (row.waits)
            entries.push({ icon: "check", text: qsTr("No answer needed"), run: send({ do: "no_answer", on: true }) })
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
