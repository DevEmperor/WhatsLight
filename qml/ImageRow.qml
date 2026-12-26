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

    // What is said in a video
    readonly property bool film: message.kind === MessageKind.Video
    readonly property bool transcribing: film && message.extra.transcribing !== undefined
    readonly property bool written: film && message.extra.transcript !== undefined
    readonly property string transcript: transcribing ? qsTr("Transcribing") + (message.extra.transcribing ? " " + message.extra.transcribing + " %" : "…")
                                       : film && message.extra.transcript || (written ? qsTr("No words recognized") : "")
    readonly property int captionHeight: hasCaption ? 7 + caption.implicitHeight + moreHeight - 3 : 0
    canTranscribe: film && !written && !transcribing && !!Core.state.speech && Core.state.speech.available

    paddingTop: 3
    paddingRight: 3
    paddingBottom: hasCaption || transcript ? 8 : 3
    paddingLeft: 3
    metaBottom: hasCaption || transcript ? 3 : 6
    lightMeta: !hasCaption && !transcript
    contentWidth: pictureWidth
    contentHeight: pictureHeight + captionHeight + (transcript ? spoken.height + 24 : 0)

    // Files that belong to the chat on the screen are fetched without a click
    function want() {
        if (message.messageId && !message.media && message.mediaState === "")
            Core.send({ do: "want", message: message.messageId })
        // GIFs move by themselves if that is wanted, until somebody stops them
        if (message.kind === MessageKind.Gif && message.media && !stopped && Ui.settings && Ui.settings.auto_gifs)
            gif.active = true
    }
    property bool stopped: false
    Component.onCompleted: want()
    // Rows are used again for other messages
    readonly property string shown: message.messageId
    onShownChanged: { stopped = false; gif.active = false; live.active = false; live.awaited = "" }
    Connections { target: row.message; function onChanged() { row.want() } }

    RoundedImage {
        id: picture
        width: row.pictureWidth
        height: row.pictureHeight
        path: row.message.media
        film: row.moving
        preview: row.message.thumbnail
        shade: !row.hasCaption
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Open %1").arg(Ui.kindName(row.message))
        Accessible.onPressAction: if (row.message.media) Ui.viewerRequested(row.message.messageId)
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler {
            onTapped: point => {
                if (!row.message.media || row.message.extra.motion && point.position.x < liveBadge.x + liveBadge.width && point.position.y < liveBadge.y + liveBadge.height)
                    return
                if (row.message.kind === MessageKind.Gif)
                    row.stopped = !(gif.active = !gif.active)
                else
                    Ui.viewerRequested(row.message.messageId)
            }
        }
    }
    Loader {
        id: gif
        anchors.fill: picture
        active: false
        sourceComponent: InlineVideo { path: row.message.media; onFinished: gif.active = false }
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
    // Some photos bring a short clip along
    Lazy {
        id: liveBadge
        x: 10
        y: 10
        z: 1
        wanted: !!row.message.extra.motion && row.message.media !== ""
        sourceComponent: Rectangle {
            id: badge
            readonly property var motion: row.message.extra.motion || ({})
            width: liveText.implicitWidth + 36
            height: 26
            radius: 13
            color: Qt.rgba(0, 0, 0, 0.5)
            onMotionChanged: if (live.awaited === row.shown && motion.path) { live.awaited = ""; live.active = true }
            Icon { x: 8; anchors.verticalCenter: parent.verticalCenter; iconName: badge.motion.loading ? "refresh" : "circle"; size: 16; color: "white" }
            Label { id: liveText; x: 28; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Live"); size: 12.5; color: "white" }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Play live photo")
            Accessible.onPressAction: play()
            TapHandler { gesturePolicy: TapHandler.WithinBounds; onTapped: badge.play() }
            function play() {
                if (motion.path)
                    live.active = !live.active
                else if (!motion.loading) {
                    live.awaited = row.shown
                    Core.send({ do: "motion", message: row.message.messageId })
                }
            }
        }
    }
    Loader {
        id: live
        property string awaited // the message whose clip is on its way
        anchors.fill: picture
        active: false
        sourceComponent: InlineVideo { path: row.message.extra.motion ? row.message.extra.motion.path || "" : ""; once: true; onFinished: live.active = false }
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
            color: Theme.chatLink
            Accessible.role: Accessible.Button
            Accessible.name: text
            Accessible.onPressAction: Core.send({ do: "unfold", message: row.message.messageId })
            TapHandler { onTapped: Core.send({ do: "unfold", message: row.message.messageId }) }
        }
    }
    Lazy {
        id: spoken
        x: 6
        y: row.pictureHeight + row.captionHeight + 6
        width: parent.width - 12
        height: visible && item ? item.implicitHeight : 0
        wanted: row.transcript !== ""
        sourceComponent: Transcript {
            message: row.message.messageId
            text: row.transcript
            times: row.message.extra.times || []
            working: row.transcribing || !row.message.extra.transcript
            onWordClicked: seconds => { Ui.resumeAt = seconds * 1000; Ui.viewerRequested(row.message.messageId) }
        }
    }
}
