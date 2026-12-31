import QtQuick
import WhatsLight

// Behind the messages: a colour, with small drawings if wanted, or a picture
Item {
    id: wallpaper

    property color ground
    property color pattern
    property string picture
    property bool doodles: true
    property bool dark: false
    property real sharpness: Screen.devicePixelRatio

    clip: true

    Rectangle { anchors.fill: parent; color: wallpaper.ground }
    // One pixel of the tile is one pixel of the screen
    Image {
        visible: wallpaper.doodles && !wallpaper.picture
        width: parent.width * wallpaper.sharpness
        height: parent.height * wallpaper.sharpness
        scale: 1 / wallpaper.sharpness
        transformOrigin: Item.TopLeft
        source: visible ? Pictures.tile(wallpaper.pattern) : ""
        sourceSize: Qt.size(Math.round(412 * wallpaper.sharpness), Math.round(412 * wallpaper.sharpness))
        fillMode: Image.Tile
        horizontalAlignment: Image.AlignLeft
        verticalAlignment: Image.AlignTop
    }
    Image {
        anchors.fill: parent
        visible: wallpaper.picture
        source: wallpaper.picture ? Pictures.whole(wallpaper.picture) : ""
        // The window changes its size more often than its screen
        sourceSize: Qt.size(Math.max(width, height) > 400 ? Screen.width * Screen.devicePixelRatio : 400, Math.max(width, height) > 400 ? Screen.height * Screen.devicePixelRatio : 400)
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        // So that messages can be read in the dark
        Rectangle { anchors.fill: parent; visible: wallpaper.dark; color: Qt.rgba(0, 0, 0, 0.4) }
    }
}
