import QtQuick
import WhatsLight

// Photo, video and GIF
Bubble {
    id: row

    readonly property bool hasCaption: message.text.length > 0
    readonly property real ratio: message.mediaWidth && message.mediaHeight ? message.mediaHeight / message.mediaWidth : 0.75
    readonly property bool moving: message.kind === MessageKind.Video || message.kind === MessageKind.Gif
    // The size is known from the message, so nothing moves when the picture arrives
    readonly property int pictureWidth: Math.min(maximumContentWidth, ratio > 1 ? 240 : 330)
    readonly property int pictureHeight: Math.max(80, Math.min(338, Math.round(pictureWidth * ratio)))
    readonly property int moreHeight: message.folded ? 22 : 0

    paddingTop: 3
    paddingRight: 3
    paddingBottom: hasCaption ? 8 : 3
    paddingLeft: 3
    metaBottom: hasCaption ? 3 : 6
    lightMeta: !hasCaption
    contentWidth: pictureWidth
    contentHeight: pictureHeight + (hasCaption ? 7 + caption.implicitHeight + moreHeight - 3 : 0)

    // Files that belong to the chat on the screen are fetched without a click
    function want() {
        if (message.messageId && !message.media && message.mediaState === "")
            Core.send({ do: "want", message: message.messageId })
    }
    Component.onCompleted: want()
    Connections { target: row.message; function onChanged() { gif.active = false; row.want() } }

    RoundedImage {
        id: picture
        width: row.pictureWidth
        height: row.pictureHeight
        path: row.moving ? "" : row.message.media
        preview: row.message.thumbnail
        shade: !row.hasCaption
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler {
            onTapped: {
                if (!row.message.media)
                    return
                if (row.message.kind === MessageKind.Gif)
                    gif.active = !gif.active
                else
                    Ui.viewerRequested(row.message.messageId)
            }
        }
    }
    Loader {
        id: gif
        anchors.fill: picture
        active: false
        sourceComponent: InlineVideo { path: row.message.media }
    }
    TransferButton {
        anchors.centerIn: picture
        visible: (!here || play) && !gif.active
        here: row.message.media.length > 0
        play: row.moving
        state_: row.message.mediaState
        percent: row.message.percent
        size_: Desktop.formatSize(row.message.fileSize)
        onDownload: Core.send({ do: "download", message: row.message.messageId })
        onActivated: row.message.kind === MessageKind.Gif ? gif.active = true : Ui.viewerRequested(row.message.messageId)
    }
    Lazy {
        x: 9
        y: row.pictureHeight - 21
        wanted: row.moving && !row.hasCaption || row.moving
        sourceComponent: Row {
            spacing: 4
            Icon { iconName: row.message.kind === MessageKind.Gif ? "gif" : "video-filled"; size: 16; color: "white"; anchors.verticalCenter: parent.verticalCenter }
            Label { visible: row.message.kind === MessageKind.Video && row.message.duration > 0; text: Ui.clock(row.message.duration); size: 12; color: "white" }
        }
    }
    BodyText {
        id: caption
        x: 6
        y: row.pictureHeight + 7
        width: parent.width - 10
        height: implicitHeight
        visible: row.hasCaption
        message: row.message
        maximumWidth: row.pictureWidth - 10
        metaWidth: row.message.folded ? 0 : row.metaWidth
    }
    Lazy {
        x: 6
        y: caption.y + caption.height
        wanted: row.message.folded
        sourceComponent: Label {
            text: qsTr("Read more")
            size: 14.2
            color: Theme.link
            TapHandler { onTapped: Core.send({ do: "unfold", message: row.message.messageId }) }
        }
    }
}
