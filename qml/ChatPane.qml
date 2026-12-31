import QtQuick
import WhatsLight

// The open chat: header, messages and the field to write
Item {
    id: pane

    readonly property var chat: Ui.chat
    property alias composer: composer
    property alias view: conversation.view
    property string entered
    onChatChanged: if (!chat) entered = ""

    Entrance { id: entrance; item: conversation; fromY: 14; time: 140 }
    // Something else than the composer stands at the bottom now
    readonly property string ending: Ui.selecting ? "selection" : closed.visible ? "closed" : looking.visible ? "looking" : ""
    onEndingChanged: turned.restart()
    Entrance { id: turned; item: foot; time: 110 }

    // Goes to a message once it is loaded
    function show(message) {
        const row = Core.timeline.rowOf(message)
        if (row < 0)
            return
        conversation.view.showRow(row)
        if (Ui.drawerCovers)
            Ui.closeDrawer()
        Ui.highlight(message)
    }

    // Asks for a day and goes there. Beside what was clicked, otherwise below the header
    function pickDay(day, from) {
        days.chosen = day ? new Date(day * 1000) : new Date()
        const edge = from ? from.mapToItem(pane, 0, from.height).y + 6 : 0
        days.y = Math.max(header.height + 10, Math.min(edge, pane.height - days.height - 10))
        days.open()
    }
    DayPicker {
        id: days
        x: Math.round((pane.width - width) / 2)
        latest: new Date()
        // It may be open for longer than a day
        onAboutToShow: latest = new Date()
        onPicked: day => {
            // Noon is on that day in every clock change
            Core.send({ do: "go_to_day", at: Math.floor(new Date(day.getFullYear(), day.getMonth(), day.getDate(), 12).getTime() / 1000) })
        }
    }
    Connections {
        target: Ui
        function onDayRequested(day, from) { pane.pickDay(day, from) }
    }

    Connections {
        target: Core.timeline
        function onReset() {
            // Another chat, not another place in this one
            if (pane.chat && pane.entered !== pane.chat.id) {
                pane.entered = pane.chat.id
                entrance.restart()
                header.enter()
            }
            const row = Core.timeline.unreadRow()
            if (row >= 0)
                conversation.view.showRow(row)
            else
                conversation.view.showEnd()
        }
    }
    Connections {
        target: conversation.view
        function onStartReached() {
            if (pane.chat && pane.chat.loaded && !pane.chat.loading && !pane.chat.complete)
                Core.send({ do: "load_older" })
        }
    }

    Wallpaper {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        ground: Theme.wallpaper
        pattern: Theme.wallpaperPattern
        picture: Theme.wallpaperPicture ? Theme.chatWallpaper : ""
        doodles: !!Ui.settings && Ui.settings.doodles
        dark: Theme.dark
    }

    MessagesPicture { id: maker; x: pane.width + 100 }

    ChatHeader { id: header; width: parent.width }
    PinBar { id: pins; anchors.top: header.bottom; width: parent.width }
    Entrance { item: pins; on: pins.visible }
    StrangerCard { id: stranger; anchors.top: pins.bottom; width: parent.width }
    Entrance { item: stranger; on: stranger.visible }

    Item {
        anchors { top: stranger.bottom; left: parent.left; right: parent.right; bottom: foot.top }
        clip: true
        Conversation {
            id: conversation
            anchors { top: parent.top; bottom: parent.bottom; horizontalCenter: parent.horizontalCenter }
            width: Math.min(parent.width, 1600)
            source: Core.timeline
            transform: entrance.shift
        }
        Rectangle {
            id: loading
            anchors.horizontalCenter: parent.horizontalCenter
            // Below the day
            y: 52
            visible: !!pane.chat && pane.chat.loading
            width: 36
            height: 36
            radius: 18
            color: Theme.composer
            Ring { anchors.centerIn: parent; size: 20; thickness: 2.2; color: Theme.accent }
        }

        // Files dropped on the chat
        DropArea {
            id: drop
            anchors.fill: parent
            enabled: !!pane.chat && !pane.chat.closed && !pane.chat.channel
            onEntered: drag => drag.accepted = drag.hasUrls
            onDropped: event => Ui.filesRequested(Desktop.localFiles(event.urls), false)
            Rectangle {
                anchors { fill: parent; margins: 20 }
                visible: drop.containsDrag
                radius: 16
                color: Theme.surfaceElevated
                opacity: 0.96
                border { width: 2; color: Theme.accent }
                Label { anchors.centerIn: parent; text: qsTr("Drop files here to send them"); size: 20; dim: true }
            }
        }
    }

    Item {
        id: foot
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: Ui.selecting ? selection.height : closed.visible || looking.visible ? 62 : composer.height

        SelectionBar { id: selection; width: parent.width; visible: Ui.selecting; onPictureWanted: (messages, run) => maker.make(messages, run) }
        Rectangle {
            id: closed
            width: parent.width
            height: 62
            visible: !Ui.selecting && !!pane.chat && pane.chat.closed !== "" && !Ui.peeking
            color: Theme.surface
            Label {
                anchors.centerIn: parent
                width: Math.min(implicitWidth, parent.width - 40)
                horizontalAlignment: Text.AlignHCenter
                text: {
                    switch (pane.chat ? pane.chat.closed : "") {
                    case "blocked": return qsTr("You blocked this contact. Click to unblock")
                    case "left": return qsTr("You can't send messages to this group because you're no longer a member")
                    case "channel": return qsTr("Only admins can write in this channel")
                    case "admins": return qsTr("Only admins can send messages")
                    }
                    return ""
                }
                size: 14.2
                dim: true
            }
            TapHandler { enabled: !!pane.chat && pane.chat.closed === "blocked"; onTapped: Core.send({ do: "block", chat: pane.chat.id, on: false }) }
        }
        // Somebody only looks into the chat, and the others are not to hear of it
        Rectangle {
            id: looking
            width: parent.width
            height: 62
            visible: !Ui.selecting && Ui.peeking
            color: Theme.surface
            Icon { id: hidden; x: 20; anchors.verticalCenter: parent.verticalCenter; iconName: "eye-off"; size: 22 }
            Column {
                anchors { left: hidden.right; leftMargin: 14; right: ends.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
                spacing: 1
                Label { width: parent.width; text: qsTr("You are only looking"); size: 14.5; strong: true }
                Label { width: parent.width; text: qsTr("The chat stays unread and no read receipt is sent"); size: 13; dim: true }
            }
            Row {
                id: ends
                anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
                spacing: 8
                PushButton { outlined: true; implicitHeight: 36; text: qsTr("Mark as read"); onClicked: Core.send({ do: "stop_peeking" }) }
                PushButton { visible: !!pane.chat && !pane.chat.closed; implicitHeight: 36; text: qsTr("Reply"); onClicked: { Ui.write(); Ui.composerFocusRequested() } }
            }
        }
        Composer { id: composer; width: parent.width; visible: !Ui.selecting && !closed.visible && !looking.visible }
    }
}
