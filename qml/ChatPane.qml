import QtQuick
import WhatsLight

// The open chat: header, messages and the field to write
Item {
    id: pane

    readonly property var chat: Ui.chat
    property alias composer: composer
    property alias view: conversation.view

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

    Connections {
        target: Core.timeline
        function onReset() {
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

    Rectangle { anchors.fill: parent; color: Theme.wallpaper }
    Item {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        clip: true
        visible: !!Ui.settings && Ui.settings.doodles
        // One pixel of the tile is one pixel of the screen
        Image {
            width: parent.width * Screen.devicePixelRatio
            height: parent.height * Screen.devicePixelRatio
            scale: 1 / Screen.devicePixelRatio
            transformOrigin: Item.TopLeft
            source: Pictures.tile(Theme.wallpaperPattern)
            sourceSize: Qt.size(Math.round(412 * Screen.devicePixelRatio), Math.round(412 * Screen.devicePixelRatio))
            fillMode: Image.Tile
            horizontalAlignment: Image.AlignLeft
            verticalAlignment: Image.AlignTop
        }
    }

    ChatHeader { id: header; width: parent.width }
    PinBar { id: pins; anchors.top: header.bottom; width: parent.width }
    StrangerCard { id: stranger; anchors.top: pins.bottom; width: parent.width }

    Item {
        anchors { top: stranger.bottom; left: parent.left; right: parent.right; bottom: foot.top }
        clip: true
        Conversation {
            id: conversation
            anchors { top: parent.top; bottom: parent.bottom; horizontalCenter: parent.horizontalCenter }
            width: Math.min(parent.width, 1600)
            source: Core.timeline
        }
        Rectangle {
            id: loading
            anchors.horizontalCenter: parent.horizontalCenter
            y: 12
            visible: !!pane.chat && pane.chat.loading
            width: 36
            height: 36
            radius: 18
            color: Theme.composer
            Icon {
                anchors.centerIn: parent
                iconName: "refresh"
                size: 20
                color: Theme.accent
                RotationAnimation on rotation { running: loading.visible; from: 0; to: 360; duration: 900; loops: Animation.Infinite }
            }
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
        height: Ui.selecting ? selection.height : closed.visible ? closed.height : composer.height

        SelectionBar { id: selection; width: parent.width; visible: Ui.selecting }
        Rectangle {
            id: closed
            width: parent.width
            height: 62
            visible: !Ui.selecting && !!pane.chat && pane.chat.closed !== ""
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
        Composer { id: composer; width: parent.width; visible: !Ui.selecting && !closed.visible }
    }
}
