import QtQuick
import QtQuick.Effects
import WhatsLight

// Everything inside the window with the chats. It is taken down while the window stays closed for a while, so nothing
// here may be the only place that knows something: that belongs into Ui, the core or Main.
Item {
    id: face

    // The window from Main.qml, or the one from ChatWindow.qml with a single chat and without the list
    required property var frame
    readonly property var settings: Core.state.settings || null
    readonly property var chat: Core.state.chat || null
    // Something is half done and would be lost
    readonly property bool busy: files.visible || Ui.editing !== "" || pane.composer.recordingHere || !!Ui.corner
                                 || !!dialogs.current && dialogs.current.visible

    function clamp(width) {
        return Math.round(Math.max(320, Math.min(width, 566, face.width * 0.5)))
    }
    function notice(text, error) { toasts.show(text, error) }
    // Keys nobody wanted: with an open chat they belong into its message
    function typed(event) {
        if (!keys || !chat || Ui.peeking || files.visible || statuses.visible || event.text < " " || event.text === "\u007f"
                || event.modifiers & (Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))
            return
        event.accepted = pane.composer.typed(event.text)
    }

    Component.onCompleted: {
        // Counts from the beginning, whatever was open the last time
        Ui.covers = 0
        if (frame.locked)
            lock.open_()
        showInvite()
        Qt.callLater(face.settle)
        if (chat)
            Core.send({ do: "restore_draft" })
    }

    Connections {
        target: face.frame
        function onLockedChanged() {
            if (!face.frame.locked)
                return lock.close()
            if (dialogs.current)
                dialogs.current.close()
            menu.close()
            flyout.close()
            palette.close()
            if (viewer.visible)
                viewer.close()
            if (paper.visible)
                paper.close()
            if (statuses.visible)
                statuses.close()
            lock.open_()
        }
        function onActiveFocusItemChanged() {
            const item = face.frame.activeFocusItem
            if (Ui.covers === 0 && item !== main && face.within(item))
                face.typing = item
        }
    }
    // A downloaded file offers once to install itself
    function settle() {
        if (!Ui.single && !frame.locked && Installation.shouldAsk())
            dialogs.show("install", {})
    }
    Connections { target: Desktop; function onNotPrepared(error, pane) { if (pane === Core.pane) toasts.show(error, true) } }
    Connections {
        target: Core
        function onHappened(name, data) {
            switch (name) {
            case "toast": toasts.show(data.text, data.error, data.undo); break
            case "insert": Ui.insertRequested(data.text); break
            case "exported": toasts.show(qsTr("Chat exported"), false, () => Desktop.showFile(data.path), qsTr("Show in folder")); break
            case "report_saved": toasts.show(qsTr("Report saved"), false, () => Desktop.showFile(data.path), qsTr("Show in folder")); break
            case "backed_up": toasts.show(qsTr("Backup saved"), false, () => Desktop.showFile(data.path), qsTr("Show in folder")); break
            case "odd_link": dialogs.show("oddLink", data); break
            case "channel_found": dialogs.show("channel", data); break
            case "show": pane.show(data.message); break
            case "gallery": viewer.showGallery(data); break
            case "file": viewer.change(data.message, { path: data.path || "", error: data.error || "", asking: !!data.asking }); break
            case "paper": paper.show(data); break
            case "files": files.add(data.paths, !!data.documents, data.caption || ""); break
            case "picture_full": if (face.wantedPicture === data.id) { viewer.showPicture(data.path, face.wantedName); face.wantedPicture = "" } break
            case "reactions": if (data.people.length) flyout.show("people", data, Ui.reactedAt, false); break
            case "versions": dialogs.show("versions", data); break
            case "receipts": Ui.receipts = data; break
            case "call_link": dialogs.show("callLink", data); break
            case "sticker": Ui.stickerMenu(data); break
            case "sticker_pack": dialogs.show("stickerPack", data); break
            case "sent": if (!data.waited) pane.view.showEnd(); break
            case "held": pane.view.showEnd(); break
            }
        }
    }
    property string wantedPicture
    property string wantedName
    Connections {
        target: Ui
        function onMenuRequested(entries, at, header) { menu.show(entries, at, header) }
        function onDialogRequested(name, data) { dialogs.show(name, data) }
        function onFlyoutRequested(kind, data, at, covering) { flyout.show(kind, data, at, covering) }
        function onToastRequested(text, error) { toasts.show(text, error) }
        function onOfferRequested(text, label, run) { toasts.show(text, false, run, label) }
        function onViewerRequested(message) { viewer.start = Ui.resumeAt; Ui.resumeAt = 0; viewer.openMessage(message) }
        function onStatusRequested(person) { statuses.show(person) }
        function onPortraitsRequested(id, title, list, first) { viewer.showPortraits(id, title, list, first) }
        function onPersonRequested(id, title) {
            if (Ui.drawer === "info" && Core.state.info && Core.state.info.id === id) {
                face.wantedPicture = id
                face.wantedName = title
                Core.send({ do: "avatar_full", id: id })
            } else {
                Ui.showInfo(id)
            }
        }
        function onFilesRequested(paths, documents) { if (paths.length && face.chat) files.add(paths, documents) }
        function onCoversChanged() { Qt.callLater(face.resume) }
    }
    // The keys go back to where they went before the menus and dialogs, unless something asked for them meanwhile
    property Item typing: null
    function within(item) { for (; item; item = item.parent) if (item === main) return true; return false }
    function resume() {
        if (Ui.covers === 0 && typing && typing.visible && !within(frame.activeFocusItem))
            typing.forceActiveFocus()
    }

    // An invite link was opened
    readonly property var invite: Core.state.invite || null
    onInviteChanged: showInvite()
    function showInvite() {
        if (invite && !dialogs.inviting) {
            dialogs.inviting = true
            dialogs.show("invite", {})
        } else if (!invite) {
            dialogs.inviting = false
        }
    }

    Item {
        id: main
        anchors.fill: parent
        visible: face.frame.ready
        // Nobody reads along while another window is in use
        layer.enabled: face.blurred
        layer.effect: MultiEffect { blurEnabled: true; blur: 1; blurMax: 40; autoPaddingEnabled: false }
        HoverHandler { id: near }
        // Handlers get every click at their place, also when a menu or dialog lies above them
        enabled: Ui.covers === 0

        Loader {
            id: left
            active: !Ui.single
            height: parent.height
            // As wide as what is in it, which a width here would overrule
            sourceComponent: Item {
                readonly property alias sidebar: sidebar
                width: sidebar.x + (sidebar.covers ? 90 : sidebar.width)
                NavBar { id: nav; height: parent.height }
                Sidebar {
                    id: sidebar
                    x: nav.width
                    property real dragged: 0
                    // Pulled further than it can shrink, the list hides
                    readonly property bool pushed: dragged > 0 && dragged < 200
                    hidden: dragged ? pushed : Ui.listHidden
                    // It gives way to the chat, until only the pictures are left
                    readonly property real most: dragged ? 566 : Math.max(320, face.width - nav.width - Ui.chatRoom)
                    readonly property real rest: face.width - nav.width
                    // Nothing of the chat could be read beside it
                    readonly property bool covers: !narrow && rest > 0 && rest - 320 < 340
                    width: narrow ? 90 : covers ? rest : Math.min(most, face.clamp(dragged || face.settings && face.settings.list_width || face.width * 0.3))
                    Binding { target: Ui; property: "cramped"; value: sidebar.rest > 0 && sidebar.rest - 320 < Ui.chatRoom }
                    Binding { target: Ui; property: "pageCovers"; value: sidebar.covers }
                    height: parent.height
                    function settle() {
                        if (!dragged)
                            return
                        if (!pushed)
                            Ui.set("list_width", width)
                        if (pushed !== Ui.listHidden)
                            Ui.showList(!pushed)
                        dragged = 0
                    }
                }
            }
        }
        Item {
            id: middle
            // The messages are laid out once for the new width, not again and again while the drawer slides
            anchors { left: left.right; right: drawer.covers || !Ui.drawer ? parent.right : drawer.left; top: parent.top; bottom: parent.bottom }
            clip: true
            // Under a page that takes all the room it stays as it is, so that it is there at once afterwards
            visible: !Ui.drawerCovers && !Ui.pageCovers
            Welcome { id: welcome; anchors.fill: parent; visible: !face.chat && !Ui.single }
            Entrance { item: welcome; on: welcome.visible }
            ChatPane { id: pane; anchors.fill: parent; visible: !!face.chat }
            FilesPanel { id: files; anchors.fill: parent; onFinished: pane.composer.focusField(); onMore: pane.composer.attach(documents ? "document" : "photos") }
            Curtain { of: files }
        }
        Drawer {
            id: drawer
            readonly property real wide: face.clamp(face.width * 0.3)
            readonly property real room: main.width - left.width
            // Without room for both, it takes the place of the chat
            readonly property bool covers: room - wide < 340
            Binding { target: Ui; property: "drawerCovers"; value: drawer.covers && Ui.drawer !== "" }
            anchors.right: parent.right
            height: parent.height
            width: covers ? room : wide
        }
        // Drag the line between the columns. It lies above both, but below what covers the whole window.
        MouseArea {
            readonly property Item sidebar: left.item ? left.item.sidebar : null
            visible: !!sidebar && !Ui.pageCovers
            x: left.width - 3
            width: 6
            height: parent.height
            cursorShape: Qt.SplitHCursor
            property real from: 0
            onPressed: mouse => from = mapToItem(main, mouse.x, 0).x - sidebar.width
            onPositionChanged: mouse => { if (pressed) sidebar.dragged = Math.max(1, mapToItem(main, mouse.x, 0).x - from) }
            onReleased: sidebar.settle()
            onDoubleClicked: Ui.listHidden ? Ui.showList(true) : Ui.set("list_width", 0)
        }
        VoiceBar { anchors { horizontalCenter: middle.horizontalCenter; top: parent.top; topMargin: Theme.headerHeight + 8 } }
        CornerVideo {}
        MediaViewer { id: viewer; anchors.fill: parent; onVisibleChanged: if (!visible) pane.composer.focusField() }
        PdfViewer { id: paper; anchors.fill: parent; onVisibleChanged: if (!visible) pane.composer.focusField() }
        StatusViewer { id: statuses; anchors.fill: parent }
        Curtain { of: viewer }
        Curtain { of: paper }
        Curtain { of: statuses }
    }

    readonly property bool blurred: !!settings && settings.privacy_screen && !inUse && !near.hovered
    property bool inUse: Qt.application.state === Qt.ApplicationActive

    Loader { anchors.fill: parent; active: !face.frame.linked && !face.frame.starting; sourceComponent: LinkPage {} }
    Column {
        anchors.centerIn: parent
        visible: face.frame.starting
        spacing: 24
        Image { anchors.horizontalCenter: parent.horizontalCenter; source: "../icons/app/whatslight.svg"; sourceSize: Qt.size(92, 92) }
        Label { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Loading your chats"); size: 15; dim: true }
    }

    Toasts { id: toasts; anchors { left: parent.left; bottom: parent.bottom; leftMargin: (Ui.single ? 0 : Theme.navWidth) + 20; bottomMargin: Ui.pageButtons ? 84 : 20 } }
    PopupMenu { id: menu }
    Flyout { id: flyout }
    Dialogs { id: dialogs; anchors.fill: parent; property bool inviting: false }
    LockScreen { id: lock }
    Palette { id: palette }

    // A bubble picture, the files to send and the like have their own keys
    readonly property bool keys: frame.ready && Ui.covers === 0 && !viewer.visible && !paper.visible
    Commands { sidebar: left.item ? left.item.sidebar : null; pane: pane; active: face.keys && !files.visible && !statuses.visible; onPaletteWanted: palette.open() }
    Shortcut {
        sequence: "Escape"
        enabled: face.keys
        onActivated: {
            if (statuses.visible) statuses.close()
            else if (files.visible) files.close()
            else if (Ui.picking) Ui.stopPicking()
            else if (Ui.selecting) Ui.stopSelecting()
            // From Status, the profile, a part of the settings and the like straight back to the chats
            else if (Ui.page !== "chats") Ui.go("chats")
            else if (face.chat && pane.composer.cancel()) return
            else if (Ui.drawer) Ui.closeDrawer()
            else if (Ui.top) Ui.pop()
            // A whole window would be gone too easily
            else if (face.chat && !Ui.single) Ui.closeChat()
            // The one the chat was found with
            else if (left.item) left.item.sidebar.endSearch()
        }
    }
    Shortcut { sequences: [StandardKey.Quit]; enabled: !face.keys; onActivated: Qt.quit() }
    Shortcut { sequences: [StandardKey.Copy]; enabled: face.keys; onActivated: Desktop.copySelection() }
}
