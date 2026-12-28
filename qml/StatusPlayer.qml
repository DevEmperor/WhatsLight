import QtQuick
import QtMultimedia
import WhatsLight

// Sound and picture of one status update. It has no controls, the viewer around it stops and goes on
Item {
    id: root

    required property string path
    property bool paused: false
    property bool mute: false
    readonly property alias duration: player.duration
    // It can be heard, and seen if there is something to see
    readonly property bool begun: loaded && (!player.hasVideo || output.sourceRect.width > 0 || first.status === Image.Ready)
    // It never will be
    readonly property bool broken: player.error !== MediaPlayer.NoError || player.mediaStatus === MediaPlayer.InvalidMedia || late
    property bool loaded: false
    property bool late: false

    onPausedChanged: paused ? player.pause() : player.play()

    MediaPlayer {
        id: player
        source: "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F")
        videoOutput: output
        audioOutput: AudioOutput { muted: root.mute || !Desktop.real }
        onMediaStatusChanged: if (mediaStatus === MediaPlayer.LoadedMedia || mediaStatus === MediaPlayer.BufferedMedia) root.loaded = true
        Component.onCompleted: if (!root.paused) play()
    }
    VideoOutput { id: output; anchors.fill: parent }
    VideoStart { id: first; path: root.path; output: output }
    // Some files open and then show nothing
    Timer { interval: 8000; running: !root.begun && !root.broken && !root.paused; onTriggered: root.late = true }
}
