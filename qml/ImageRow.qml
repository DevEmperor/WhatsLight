import QtQuick
import Homilia

Bubble {
    id: row

    readonly property bool hasCaption: message.text.length > 0
    readonly property real ratio: message.mediaWidth ? message.mediaHeight / message.mediaWidth : 0.75
    // The size is known from the message, so nothing moves when the picture arrives
    readonly property int pictureWidth: Math.min(maximumContentWidth, ratio > 1 ? 240 : 330)
    readonly property int pictureHeight: Math.min(338, Math.round(pictureWidth * ratio))

    paddingTop: 3
    paddingRight: 3
    paddingBottom: hasCaption ? 8 : 3
    paddingLeft: 3
    metaBottom: hasCaption ? 3 : 6
    lightMeta: !hasCaption
    contentWidth: pictureWidth
    contentHeight: pictureHeight + (hasCaption ? 7 + caption.implicitHeight - 3 : 0)

    Rectangle {
        width: row.pictureWidth
        height: row.pictureHeight
        radius: 6
        color: Theme.bubbleOverlay
    }
    RoundedImage {
        id: picture
        width: row.pictureWidth
        height: row.pictureHeight
        radius: 6
        source: row.message.media ? "image://demo/" + row.message.media : ""
        // Shade behind the white time
        shade: row.hasCaption ? 0 : 0.5
    }
    MessageText {
        id: caption
        x: 6
        y: row.pictureHeight + 7
        width: parent.width - 10
        height: implicitHeight
        visible: row.hasCaption
        message: row.message
        font.pointSize: Theme.textSize
        lineHeight: Theme.textLineHeight
        maximumWidth: row.pictureWidth - 10
        metaWidth: row.metaWidth
        color: Theme.content
        linkColor: Theme.link
    }
}
