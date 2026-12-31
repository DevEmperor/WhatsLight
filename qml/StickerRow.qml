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
    // Rows are used again for other messages
    readonly property string shown: message.messageId
    onShownChanged: { player.active = false; player.awaited = "" }
    Connections { target: row.message; function onChanged() { row.want() } }

    Image {
        anchors.fill: parent
        visible: !picture.ready
        source: Pictures.preview(row.message.thumbnail)
        property real sharpness: Screen.devicePixelRatio
        sourceSize: Qt.size(width * sharpness, height * sharpness)
        asynchronous: true
    }
    AnimatedPicture {
        id: picture
        anchors.fill: parent
        path: row.message.media
        // Without animations it only moves under the pointer
        playing: !Ui.settings || Ui.settings.animations || over.hovered
        HoverHandler { id: over; cursorShape: row.message.media ? Qt.PointingHandCursor : Qt.ArrowCursor }
        // Keeps it among the favorites or in a pack
        TapHandler {
            enabled: row.message.media.length > 0 && !Ui.selecting
            onTapped: point => Ui.aboutSticker(row.message.messageId, picture, point.position.x, point.position.y)
        }
    }
    // Some stickers can be heard, but not in a picture
    Lazy {
        anchors { left: parent.left; top: parent.top }
        wanted: !!row.message.extra.sound && !row.still
        sourceComponent: IconButton {
            readonly property var sound: row.message.extra.sound || ({})
            onSoundChanged: if (player.awaited === row.shown && sound.path) { player.awaited = ""; player.active = true }
            width: 32
            height: 32
            iconSize: 18
            fill: Qt.rgba(0, 0, 0, 0.5)
            tint: "white"
            iconName: player.active ? "speaker" : "play"
            hint: qsTr("Play sound")
            onClicked: {
                if (sound.path) {
                    player.active = !player.active
                } else if (!sound.loading) {
                    player.awaited = row.shown
                    Core.send({ do: "motion", message: row.message.messageId })
                }
            }
        }
    }
    Loader {
        id: player
        property string awaited // the message whose sound is on its way
        active: false
        sourceComponent: InlineVideo { path: row.message.extra.sound ? row.message.extra.sound.path || "" : ""; sound: true; onFinished: player.active = false }
    }
    TransferButton {
        anchors.centerIn: parent
        here: row.message.media.length > 0
        state_: row.message.mediaState
        error: row.message.mediaError
        percent: row.message.percent
        onDownload: Core.send({ do: "download", message: row.message.messageId })
    }
}
