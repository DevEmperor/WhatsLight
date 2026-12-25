import QtQuick
import WhatsLight

// Small square picture in the details of a chat
Item {
    id: tile

    required property var item

    RoundedImage { anchors.fill: parent; path: tile.item.video ? "" : tile.item.path || ""; preview: tile.item.thumbnail || ""; radius: 8; shade: !!tile.item.video }
    Row {
        anchors { left: parent.left; bottom: parent.bottom; margins: 5 }
        visible: !!tile.item.video
        spacing: 3
        Icon { iconName: "video-filled"; size: 14; color: "white" }
        Label { text: Ui.clock(tile.item.seconds || 0); size: 11.5; color: "white" }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: Ui.viewerRequested(tile.item.message) }
}
