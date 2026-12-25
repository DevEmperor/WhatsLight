import QtQuick
import QtMultimedia
import WhatsLight

// Sound and picture of a status update. It has no controls, the viewer around it stops and goes on
Item {
    id: root

    property string path
    property bool paused: false
    property bool mute: false

    onPausedChanged: paused ? player.pause() : player.play()

    MediaPlayer {
        id: player
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: AudioOutput { muted: root.mute || !Desktop.real }
        onSourceChanged: if (!root.paused) play()
        Component.onCompleted: if (!root.paused) play()
    }
    VideoOutput { id: output; anchors.fill: parent }
    Label { anchors.centerIn: parent; visible: player.error !== MediaPlayer.NoError; text: qsTr("This status update can't be played"); size: 15; color: "white" }
}
