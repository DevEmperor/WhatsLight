import QtQuick
import QtQuick.Effects
import WhatsLight

Window {
    id: window

    property string themeName
    readonly property var settings: Core.state.settings || null
    readonly property var link: Core.state.link || null
    readonly property bool linked: link !== null && link.linked
    readonly property bool starting: link === null || link.state === "starting" && !link.linked
    readonly property var chat: Core.state.chat || null
    readonly property var counts: Core.state.counts || null

    function applyTheme() {
        const name = themeName || (settings ? settings.theme : "system")
        Theme.mode = name === "dark" ? Theme.Dark : name === "light" ? Theme.Light : Theme.System
    }
    function clamp(width) {
        return Math.round(Math.max(320, Math.min(width, 566, window.width * 0.5)))
    }

    width: 1280
    height: 800
    minimumWidth: 748
    minimumHeight: 512
    title: counts && counts.messages ? "(" + counts.messages + ") WhatsLight" : "WhatsLight"
    color: Theme.surface

    onSettingsChanged: {
        applyTheme()
        if (settings)
            Desktop.showTray(settings.tray)
    }
    readonly property var look: Ui.lookOf(chat ? chat.id : "")
    Binding { target: Theme; property: "chatTheme"; value: window.look.theme }
    Binding { target: Theme; property: "chatWallpaper"; value: window.look.wallpaper }
    Binding { target: Desktop; property: "quiet"; value: !!Ui.more.quiet }
    Binding { target: Desktop; property: "lockable"; value: !!window.settings && window.settings.app_lock }
    onCountsChanged: if (counts) Desktop.setUnread(counts.chats, counts.messages)
    onActiveChanged: Core.send({ do: "focus", on: active })
    Component.onCompleted: applyTheme()
    onClosing: close => {
        if (settings && settings.tray && Desktop.hasTray) {
            close.accepted = false
            window.hide()
        } else {
            Qt.quit()
        }
    }

    Connections {
        target: Desktop
        function onOpenChat(chat, message) { window.show(); window.raise(); window.requestActivate(); Ui.openChat(chat, message) }
        function onReply(chat, text) { Core.send({ do: "send_text", chat: chat, text: text }); Core.send({ do: "mark_read", chat: chat }) }
        function onMarkRead(chat) { Core.send({ do: "mark_read", chat: chat }) }
        function onAnswerCall() { Core.send(window.call && window.call.second ? { do: "second_call", on: true } : { do: "answer_call" }) }
        function onDeclineCall() { Core.send(window.call && window.call.second ? { do: "second_call", on: false } : { do: "decline_call" }) }
        function onQuitRequested() { Qt.quit() }
        function onNotPrepared(error) { toasts.show(error, true) }
        function onToggleRequested() { window.visible && window.active ? window.hide() : Desktop.raise() }
        function onQuietRequested(on) { Ui.set("quiet_until", on ? -1 : 0) }
        function onLockRequested() { if (window.settings && window.settings.app_lock) Core.send({ do: "lock" }) }
        function onSendRequested(files) {
            window.whenOpen(() => Ui.dialog("person", { title: qsTr("Send to"), chats: true, run: person => Ui.openWith(person.id, files) }))
        }
        function onPageRequested(page) {
            window.whenOpen(() => {
                Ui.go(page === "new-chat" ? "chats" : page)
                if (page === "new-chat")
                    Ui.push("newChat")
            })
        }
    }

    // What the desktop wants waits for the code, and for the phone to be linked
    readonly property bool locked: !!Ui.more.locked
    readonly property bool ready: linked && !locked
    property var pending: null
    function whenOpen(run) {
        pending = run
        if (ready)
            goOn()
    }
    function goOn() {
        const run = pending
        pending = null
        if (run)
            run()
    }
    onReadyChanged: if (ready) Qt.callLater(goOn)
    onLockedChanged: {
        if (!locked)
            return lock.close()
        if (dialogs.current)
            dialogs.current.close()
        menu.close()
        palette.close()
        if (viewer.visible)
            viewer.close()
        if (statuses.visible)
            statuses.close()
        lock.open_()
    }
    Guard {
        on: !!window.settings && window.settings.app_lock && !window.locked && !window.calling
        seconds: window.settings ? window.settings.lock_after * 60 : 0
        onExpired: Core.send({ do: "lock" })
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
            case "toast": toasts.show(data.text, data.error, data.undo); break
            case "insert": Ui.insertRequested(data.text); break
            case "exported": toasts.show(qsTr("Chat exported"), false, () => Desktop.showFile(data.path), qsTr("Show in folder")); break
            case "channel_found": dialogs.show("channel", data); break
            case "clipboard": Desktop.copy(data.text); break
            case "browse": Desktop.openUrl(data.url); break
            case "show": pane.show(data.message); break
            case "gallery": viewer.showGallery(data); break
            case "file": viewer.arrived(data.message, data.path); break
            case "files": files.add(data.paths, !!data.documents, data.caption || ""); break
            case "picture_full": if (window.wantedPicture === data.id) { viewer.showPicture(data.path, window.wantedName); window.wantedPicture = "" } break
            case "reactions": dialogs.show("reactions", data); break
            case "votes": dialogs.show("votes", data); break
            case "receipts": Ui.receipts = data; break
            case "call_link": dialogs.show("callLink", data); break
            case "sticker_pack": dialogs.show("stickerPack", data); break
            case "notify": Desktop.notify(data); break
            case "notify_close": Desktop.closeNotification(data.chat); break
            case "call": Desktop.announceCall(data); break
            case "call_answered": Desktop.closeCall(); break
            case "sent":
                if (window.settings && window.settings.outgoing_sound)
                    Desktop.play("sent")
                pane.view.showEnd()
                break
            }
        }
    }
    property string wantedPicture
    property string wantedName
    Connections {
        target: Ui
        function onMenuRequested(entries, at, header) { menu.show(entries, at, header) }
        function onDialogRequested(name, data) { dialogs.show(name, data) }
        function onToastRequested(text, error) { toasts.show(text, error) }
        function onOfferRequested(text, label, run) { toasts.show(text, false, run, label) }
        function onViewerRequested(message) { viewer.start = Ui.resumeAt; Ui.resumeAt = 0; viewer.openMessage(message) }
        function onStatusRequested(person) { statuses.show(person) }
        function onPersonRequested(id, title) {
            if (Ui.drawer === "info" && Core.state.info && Core.state.info.id === id) {
                window.wantedPicture = id
                window.wantedName = title
                Core.send({ do: "avatar_full", id: id })
            } else {
                Ui.showInfo(id)
            }
        }
        function onFilesRequested(paths, documents) { if (paths.length && window.chat) files.add(paths, documents) }
    }
    // The keys go back to where they went before the menus and dialogs, unless something asked for them meanwhile
    property Item typing: null
    function within(item) { for (; item; item = item.parent) if (item === main) return true; return false }
    function resume() {
        if (Ui.covers === 0 && typing && typing.visible && !within(activeFocusItem))
            typing.forceActiveFocus()
    }
    onActiveFocusItemChanged: if (Ui.covers === 0 && activeFocusItem !== main && within(activeFocusItem)) typing = activeFocusItem
    Connections { target: Ui; function onCoversChanged() { Qt.callLater(window.resume) } }

    // An invite link was opened
    readonly property var invite: Core.state.invite || null
    onInviteChanged: if (invite && !dialogs.inviting) { dialogs.inviting = true; dialogs.show("invite", {}) } else if (!invite) dialogs.inviting = false

    Item {
        id: main
        anchors.fill: parent
        visible: window.ready
        // Nobody reads along while another window is in use
        layer.enabled: window.blurred
        layer.effect: MultiEffect { blurEnabled: true; blur: 1; blurMax: 40; autoPaddingEnabled: false }
        HoverHandler { id: near }
        // Handlers get every click at their place, also when a menu or dialog lies above them
        enabled: Ui.covers === 0

        NavBar { id: nav; height: parent.height }
        Sidebar {
            id: sidebar
            x: nav.width
            property real dragged: 0
            width: window.clamp(dragged || window.settings && window.settings.list_width || window.width * 0.3)
            height: parent.height
        }
        // Drag the line between the columns
        MouseArea {
            x: sidebar.x + sidebar.width - 3
            z: 2
            width: 6
            height: parent.height
            cursorShape: Qt.SplitHCursor
            property real from: 0
            onPressed: mouse => from = mapToItem(main, mouse.x, 0).x - sidebar.width
            onPositionChanged: mouse => { if (pressed) sidebar.dragged = mapToItem(main, mouse.x, 0).x - from }
            onReleased: if (sidebar.dragged) { Ui.set("list_width", sidebar.width); sidebar.dragged = 0 }
            onDoubleClicked: Ui.set("list_width", 0)
        }
        Item {
            id: middle
            anchors { left: sidebar.right; right: drawer.covers ? parent.right : drawer.left; top: parent.top; bottom: parent.bottom }
            clip: true
            visible: !Ui.drawerCovers
            Welcome { anchors.fill: parent; visible: !window.chat }
            ChatPane { id: pane; anchors.fill: parent; visible: !!window.chat }
            FilesPanel { id: files; anchors.fill: parent; onFinished: pane.composer.focusField(); onMore: pane.composer.attach(documents ? "document" : "photos") }
        }
        Drawer {
            id: drawer
            readonly property real wide: window.clamp(window.width * 0.3)
            readonly property real room: main.width - nav.width - sidebar.width
            // Without room for both, it takes the place of the chat
            readonly property bool covers: room - wide < 340
            Binding { target: Ui; property: "drawerCovers"; value: drawer.covers && Ui.drawer !== "" }
            anchors.right: parent.right
            height: parent.height
            width: !Ui.drawer ? 0 : covers ? room : wide
            visible: width > 0
        }
        VoiceBar { anchors { horizontalCenter: middle.horizontalCenter; top: parent.top; topMargin: Theme.headerHeight + 8 } }
        CornerVideo {}
        MediaViewer { id: viewer; anchors.fill: parent; onVisibleChanged: if (!visible) pane.composer.focusField() }
        StatusViewer { id: statuses; anchors.fill: parent }
    }

    readonly property bool blurred: !!settings && settings.privacy_screen && !inUse && !near.hovered
    property bool inUse: Qt.application.state === Qt.ApplicationActive

    Loader { anchors.fill: parent; active: !window.linked && !window.starting; sourceComponent: LinkPage {} }
    Column {
        anchors.centerIn: parent
        visible: window.starting
        spacing: 24
        Image { anchors.horizontalCenter: parent.horizontalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(92, 92) }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Loading your chats"); size: 15; dim: true }
    }

    Toasts { id: toasts; anchors { left: parent.left; bottom: parent.bottom; leftMargin: Theme.navWidth + 20; bottomMargin: 20 } }
    PopupMenu { id: menu }
    Dialogs { id: dialogs; anchors.fill: parent; property bool inviting: false }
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

    LockScreen { id: lock }
    Palette { id: palette }
    // A bubble picture, the files to send and the like have their own keys
    readonly property bool keys: ready && Ui.covers === 0 && !viewer.visible
    Commands { sidebar: sidebar; pane: pane; active: window.keys && !files.visible && !statuses.visible; onPaletteWanted: palette.open() }
    Shortcut {
        sequence: "Escape"
        enabled: window.keys
        onActivated: {
            if (statuses.visible) statuses.close()
            else if (files.visible) files.close()
            else if (Ui.picking) Ui.stopPicking()
            else if (Ui.selecting) Ui.stopSelecting()
            else if (window.chat && pane.composer.cancel()) return
            else if (Ui.drawer) Ui.closeDrawer()
            else if (Ui.top) Ui.pop()
            else if (window.chat) Ui.closeChat()
        }
    }
    Shortcut { sequences: [StandardKey.Quit]; enabled: !window.keys; onActivated: Qt.quit() }
    Shortcut { sequences: [StandardKey.Copy]; enabled: window.keys; onActivated: Desktop.copySelection() }
}
