import QtQuick
import WhatsLight

Bubble {
    id: row

    readonly property bool animated: !!message.extra.animated

    background: false
    metaChip: true
    paddingTop: 0
    paddingRight: 0
    paddingBottom: 6
    paddingLeft: 0
    contentWidth: animated ? 190 : 160
    contentHeight: contentWidth

    function want() {
        if (message.messageId && !message.media && message.mediaState === "")
            Core.send({ do: "want", message: message.messageId })
    }
    Component.onCompleted: want()
    Connections { target: row.message; function onChanged() { row.want() } }

    Image {
        anchors.fill: parent
        visible: !picture.ready
        source: Pictures.preview(row.message.thumbnail)
        sourceSize: Qt.size(width * Screen.devicePixelRatio, height * Screen.devicePixelRatio)
        asynchronous: true
    }
    AnimatedPicture {
        id: picture
        anchors.fill: parent
        path: row.message.media
    }
    TransferButton {
        anchors.centerIn: parent
        here: row.message.media.length > 0
        state_: row.message.mediaState
        percent: row.message.percent
        onDownload: Core.send({ do: "download", message: row.message.messageId })
    }
}
