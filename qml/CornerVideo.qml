import QtQuick
import WhatsLight

// A video that keeps playing in the corner while the chats are used. It can be moved
Rectangle {
    id: corner

    readonly property var film: Ui.corner

    visible: film !== null
    width: 340
    height: 214
    radius: 14
    color: "black"
    clip: true
    border { width: 1; color: Theme.divider }
    // Back to its corner for the next video
    onVisibleChanged: if (visible) { x = parent.width - width - 24; y = parent.height - height - 90 }

    Connections {
        target: corner.parent
        function onWidthChanged() { corner.x = Math.max(8, Math.min(corner.x, corner.parent.width - corner.width - 8)) }
        function onHeightChanged() { corner.y = Math.max(8, Math.min(corner.y, corner.parent.height - corner.height - 8)) }
    }
    DragHandler {
        xAxis { minimum: 8; maximum: corner.parent.width - corner.width - 8 }
        yAxis { minimum: 8; maximum: corner.parent.height - corner.height - 8 }
    }
    HoverHandler { id: hover }
    // The message below would open its menu
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.RightButton | Qt.MiddleButton }
    Loader {
        id: player
        anchors.fill: parent
        active: corner.visible
        sourceComponent: VideoPlayer { path: corner.film ? corner.film.path : ""; start: corner.film ? corner.film.position : 0; small: true; radius: corner.radius }
    }
    Row {
        anchors { right: parent.right; top: parent.top; margins: 6 }
        visible: hover.hovered
        spacing: 4
        IconButton {
            width: 34
            height: 34
            iconSize: 20
            fill: Qt.rgba(0, 0, 0, 0.55)
            tint: "white"
            iconName: "open-in-new"
            hint: qsTr("Back to the large view")
            onClicked: {
                const message = corner.film.message
                Ui.resumeAt = player.item.position
                Ui.corner = null
                Ui.viewerRequested(message)
            }
        }
        IconButton { width: 34; height: 34; iconSize: 20; fill: Qt.rgba(0, 0, 0, 0.55); tint: "white"; iconName: "close"; hint: qsTr("Close"); onClicked: Ui.corner = null }
    }
}
