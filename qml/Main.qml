import QtQuick
import WhatsLight

// The window with the chats, and everything that goes on while it is closed: notifications, tones, calls, the lock and
// what the desktop asks for. What there is to see lies in Interface.qml and goes when nobody has looked for a while.
Window {
    id: window

    property alias themeName: look.themeName
    readonly property var settings: Core.state.settings || null
    readonly property var link: Core.state.link || null
    readonly property bool linked: link !== null && link.linked
    readonly property bool starting: link === null || link.state === "starting" && !link.linked
    // Of all accounts together
    readonly property var accounts: Core.state.accounts || null

    width: 1280
    height: 800
    minimumWidth: 640
    minimumHeight: 512
    title: accounts && accounts.messages ? "(" + accounts.messages + ") WhatsLight" : "WhatsLight"
    color: Theme.surface
    contentItem { x: Theme.nudge; y: Theme.nudge }
    // Only as a choice, the frame of the system is what most people know
    readonly property bool ownFrame: !!settings && settings.own_frame
    flags: ownFrame ? Qt.Window | Qt.FramelessWindowHint : Qt.Window
    TitleBar { id: titleBar; frame: window; width: parent.width; visible: window.ownFrame && window.visibility !== Window.FullScreen }
    ResizeEdges { anchors.fill: parent; z: 1; frame: window; visible: window.ownFrame && window.visibility === Window.Windowed }

    WindowLook { id: look }
    onSettingsChanged: if (settings) Desktop.showTray(settings.tray)
    Binding { target: Desktop; property: "plainTray"; value: !!window.settings && window.settings.tray_plain }
    // Most people always have something unread. So the dot means that something came since they looked, unless they choose
    Binding { target: Desktop; property: "trayDot"; value: !!window.accounts && (window.settings && !window.settings.tray_new ? window.accounts.messages > 0 : window.accounts.unseen) }
    Binding { target: Desktop; property: "quiet"; value: !!Ui.more.quiet }
    Binding {
        target: Desktop
        property: "menu"
        value: ({
            accounts: window.accounts ? window.accounts.list : [], linked: window.linked, locked: window.locked,
            recent: window.ready && Core.state.recent || [], unread: !!Core.state.counts && Core.state.counts.chats > 0,
            lockable: !!window.settings && window.settings.app_lock,
            call: !window.call || !window.call.live ? "" : window.call.incoming ? "incoming" : window.call.muted ? "muted" : "running"
        })
    }
    onAccountsChanged: if (accounts) Desktop.setUnread(accounts.chats, accounts.messages)
    onActiveChanged: Core.send({ do: "focus", on: active })
    Component.onCompleted: Ui.window = window
    onClosing: close => {
        if (settings && settings.tray && Desktop.hasTray) {
            close.accepted = false
            window.hide()
        } else {
            Qt.quit()
        }
    }

    // What there is to see. A window that stays closed only takes memory for it.
    property alias face: inside.item
    property int restAfter: 120000
    onVisibleChanged: if (visible) inside.active = true
    Loader {
        id: inside
        anchors { fill: parent; topMargin: titleBar.visible ? titleBar.height : 0 }
        focus: true
        active: false
        sourceComponent: Interface { frame: window }
        Keys.onPressed: event => { if (item) item.typed(event) }
        onLoaded: window.goOn()
    }
    Timer {
        interval: window.restAfter
        running: inside.active && !window.visible && !window.calling && Desktop.preparing === 0 && !(inside.item && inside.item.busy)
        onTriggered: {
            inside.active = false
            Ui.commands = []
            Ui.pointed = null
            Desktop.tidy()
        }
    }
    // Nothing of the account before stays in the window
    function changeAccount() {
        const open = inside.active
        inside.active = false
        Ui.reset()
        // By then the state of the new one has arrived
        if (open)
            Qt.callLater(() => { inside.active = true })
    }

    Connections {
        target: Desktop
        function onOpenChat(account, chat, message) {
            // One with a window of its own shows the message there
            if (chat && Desktop.raiseChat(account, chat))
                return message ? Ui.openChat(chat, message, account) : undefined
            Desktop.raise()
            chat ? Ui.openChat(chat, message, account) : Ui.showAccount(account)
        }
        function onReply(account, chat, text) {
            Core.send({ do: "send_text", chat: chat, text: text, account: account })
            Core.send({ do: "mark_read", chat: chat, account: account })
        }
        function onMarkRead(account, chat) { Core.send({ do: "mark_read", chat: chat, account: account }) }
        function onNotificationAction(account, chat, message, name) {
            const about = { chat: chat, message: message, account: account }
            switch (name) {
            case "reminder_done": Core.send(Object.assign({ do: "remind", at: 0 }, about)); break
            case "react": Core.send(Object.assign({ do: "quick_reaction" }, about)); break
            case "reminder_later": Core.send(Object.assign({ do: "remind_later" }, about)); break
            }
        }
        // From the window of a chat: something that needs the list, or an answer in a chat that is not open anywhere
        function onHandedOver(account, chat, what, data) {
            if (chat && Desktop.hasWindow(account, chat))
                return
            Desktop.raise()
            const run = () => Ui.take(chat, what, data)
            if (!window.accounts || window.accounts.shown === account)
                return window.whenOpen(run)
            // It waits until everything of the other account is there
            window.pending = run
            Ui.showAccount(account)
        }
        function onAccountRequested(account) { Desktop.raise(); Ui.showAccount(account) }
        function onAnswerCall() { Core.send(window.call && window.call.second ? { do: "second_call", on: true } : { do: "answer_call" }) }
        function onDeclineCall() { Core.send(window.call && window.call.second ? { do: "second_call", on: false } : { do: "decline_call" }) }
        function onQuitRequested() { Qt.quit() }
        function onToggleRequested() { window.visible && window.active ? window.hide() : Desktop.raise() }
        function onCallKeyPressed(what) { if (what !== "show") window.globalKey(what) }
        function onQuietRequested(length) { Ui.quiet(length) }
        function onLockRequested() { if (window.settings && window.settings.app_lock) Core.send({ do: "lock" }) }
        function onSendRequested(files) {
            window.whenOpen(() => Ui.dialog("person", { title: qsTr("Send to"), chats: true, run: person => Ui.openWith(person.id, files) }))
        }
        function onPageRequested(page) {
            window.whenOpen(() => {
                if (page === "mark-read")
                    return Ui.dialog("markAllRead")
                Ui.go(page === "new-chat" ? "chats" : page)
                if (page === "new-chat")
                    Ui.push("newChat")
            })
        }
    }

    // Dictionaries for the text field, also of the chats in windows of their own
    Binding { target: Spelling; property: "proxy"; value: window.settings && window.settings.proxy || "" }
    Binding { target: Spelling; property: "on"; value: !!window.settings && window.settings.spelling }
    Binding { target: Spelling; property: "wanted"; value: window.settings && window.settings.spelling_languages || [] }
    Connections {
        target: Spelling
        // Somebody who loads one wants to write in it
        function onDownloaded(code) {
            Ui.set("spelling_languages", (window.settings.spelling ? Spelling.used : []).filter(one => one !== code).concat(code))
            Ui.set("spelling", true)
        }
        // The dialog says it itself
        function onFailed(code, why) { if (!Ui.covers) Ui.toast(why, true) }
    }

    // Newer versions. Nothing somebody does here is interrupted by the restart after an update
    Binding { target: Updater; property: "proxy"; value: window.settings && window.settings.proxy || "" }
    Binding { target: Updater; property: "daily"; value: !!window.settings && window.settings.updates }
    Binding { target: Updater; property: "busy"; value: window.calling || Desktop.preparing > 0 || Desktop.busy || !!(inside.item && inside.item.busy) }
    Connections { target: Updater; function onNewsWanted() { Desktop.raise(); window.whenOpen(() => Ui.dialog("news")) } }

    // Keys that work in every window
    Binding { target: GlobalKeys; property: "wanted"; value: Desktop.real }
    Connections { target: GlobalKeys; function onPressed(what) { window.globalKey(what) } }
    function globalKey(what) {
        const call = window.call && window.call.live ? window.call : null
        const waiting = !!call && (call.incoming || !!call.second)
        switch (what) {
        case "show":
            window.visible && window.active ? window.hide() : Desktop.raise()
            break
        case "mute":
            if (call && !call.incoming)
                Core.send({ do: "mute_call", on: !call.muted })
            break
        case "accept":
            if (waiting)
                Core.send(call.second ? { do: "second_call", on: true } : { do: "answer_call" })
            break
        case "end":
            if (call)
                Core.send(call.second ? { do: "second_call", on: false } : { do: waiting ? "decline_call" : "hang_up" })
            break
        }
    }

    // What the desktop wants waits for the code, and for the phone to be linked
    readonly property bool locked: !!Ui.more.locked
    readonly property bool ready: linked && !locked
    property var pending: null
    function whenOpen(run) {
        pending = run
        goOn()
    }
    function goOn() {
        if (!ready || !inside.item)
            return
        const run = pending
        pending = null
        if (run)
            run()
    }
    onReadyChanged: if (ready) Qt.callLater(goOn)
    Guard {
        on: !!window.settings && window.settings.app_lock && !window.locked && !window.calling
        seconds: window.settings ? window.settings.lock_after * 60 : 0
        onExpired: Core.send({ do: "lock" })
    }
    ChatSearch {
        id: chatSearch
        on: Desktop.real && !!window.settings && !!window.settings.desktop_search
        onAsked: (query, question) => Core.send({ do: "lookup", query: query, ask: question })
        onOpened: (account, chat, peek) => {
            if (Desktop.raiseChat(account, chat))
                return
            Desktop.raise()
            if (peek)
                Core.send({ do: "peek", account: account, chat: chat })
            else
                Ui.openChat(chat, undefined, account)
        }
    }
    MediaKeys {
        id: mediaKeys
        readonly property var playing: Core.state.voice ? Core.state.voice.playing || null : null
        pauseOthers: !!window.settings && window.settings.pause_media
        // Nothing for a call, which has its own way with the sound
        voice: !playing || playing.state !== "playing" && playing.state !== "paused" || window.calling || !Desktop.real ? ({})
               : { message: playing.message, person: window.locked || !window.settings.previews ? "" : playing.title || "", paused: playing.state === "paused", position: playing.position, total: playing.total }
        onRaised: Desktop.raise()
        onToggled: Core.send({ do: "play", message: playing.message })
        onStopped: Core.send({ do: "stop_voice" })
        onSought: to => Core.send({ do: "seek", message: playing.message, to: to })
    }
    Connections {
        target: Core
        function onHappened(name, data) {
            switch (name) {
            case "clipboard": Desktop.copy(data.text); break
            case "browse": Desktop.openUrl(data.url); break
            case "notify": Desktop.notify(data); break
            case "notify_close": Desktop.closeNotification(data.account, data.chat); break
            case "account_shown":
                window.changeAccount()
                if (data.text)
                    window.whenOpen(() => Ui.toast(data.text))
                break
            case "looked_up": chatSearch.answer(data.ask, data.chats); break
            case "restart": Desktop.restart(); break
            case "call": Desktop.announceCall(data); break
            case "call_answered": Desktop.closeCall(); break
            case "sent":
                if (window.settings && window.settings.outgoing_sound)
                    Desktop.play("sent")
                break
            }
        }
    }

    CallWindow { transientParent: null }
    IncomingCall { transientParent: null }
    // The computer stays awake while a call rings or goes on, and tones belong to no window
    readonly property var call: Core.state.call || null
    readonly property string callTone: call && call.tone || ""
    readonly property bool calling: !!call && call.live && !(call.incoming && call.quiet)
    readonly property bool callSeen: calling && (call.camera || call.remoteVideo || call.people.some(person => person.video))
    onCallToneChanged: Desktop.setTone(callTone)
    onCallingChanged: Desktop.callRunning(calling, callSeen, !!settings.pause_media)
    onCallSeenChanged: if (calling) Desktop.callRunning(true, callSeen, !!settings.pause_media)
}
