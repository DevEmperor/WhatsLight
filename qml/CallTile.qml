import QtQuick
import WhatsLight

// One person in a group call: the camera or the shared screen, or the picture without one
Rectangle {
    id: tile

    property var person: ({}) // {id, name, own, video, muted, hand, screen, joined}
    property bool pinned: false
    readonly property bool small: height < 150
    readonly property bool tight: height < 80 // no room for a name
    signal chosen()

    radius: 14
    color: "#1c2529"
    Accessible.role: Accessible.Graphic
    Accessible.name: person.own ? qsTr("You") : person.name || ""
    Accessible.description: [person.muted ? qsTr("Muted") : "", person.hand ? qsTr("Hand raised") : "", person.screen ? qsTr("Shares the screen") : ""].filter(part => part).join(", ")

    Avatar {
        anchors.centerIn: parent
        visible: !video.visible
        size: Math.max(32, Math.min(112, tile.height * 0.5))
        person: tile.person.id || ""
    }
    RoundedCallVideo {
        id: video
        anchors.fill: parent
        radius: tile.radius
        visible: !!tile.person.video && active
        slot: tile.person.own ? "local" : tile.person.id || ""
        mirrored: !!tile.person.own && !tile.person.screen
        // Nothing of a screen may be cut off
        fill: !tile.person.screen
    }
    Rectangle {
        anchors { left: parent.left; bottom: parent.bottom; margins: tile.small ? 6 : 10 }
        visible: !tile.tight
        width: line.width + 16
        height: tile.small ? 22 : 26
        radius: height / 2
        color: Qt.rgba(0, 0, 0, 0.55)
        Row {
            id: line
            x: 8
            anchors.verticalCenter: parent.verticalCenter
            spacing: 5
            Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!tile.person.muted; iconName: "mic-off"; size: 15; color: "white" }
            Icon { anchors.verticalCenter: parent.verticalCenter; visible: !!tile.person.screen; iconName: "screen"; size: 15; color: "white" }
            Label {
                width: Math.min(implicitWidth, tile.width - (tile.small ? 60 : 80))
                text: tile.person.name || ""
                size: tile.small ? 12 : 13.5
                color: "white"
            }
        }
    }
    Rectangle {
        anchors { left: parent.left; top: parent.top; margins: tile.small ? 6 : 10 }
        visible: !!tile.person.hand
        width: tile.tight ? 20 : 30
        height: width
        radius: width / 2
        color: "#ffd279"
        Icon { anchors.centerIn: parent; iconName: "hand-filled"; size: parent.width * 0.6; color: "#0a0a0a" }
    }
    IconButton {
        anchors { right: parent.right; top: parent.top; margins: 6 }
        visible: hover.hovered || tile.pinned
        width: 34
        height: 34
        iconSize: 19
        iconName: tile.pinned ? "pin-filled" : "pin"
        tint: "white"
        fill: Qt.rgba(0, 0, 0, 0.55)
        hint: tile.pinned ? qsTr("Unpin") : qsTr("Pin")
        onClicked: tile.chosen()
    }
    HoverHandler { id: hover }
    TapHandler { onDoubleTapped: tile.chosen() }
}
