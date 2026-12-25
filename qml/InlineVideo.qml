import QtQuick
import QtMultimedia
import WhatsLight

// Plays a GIF or a round video message in place, again and again
Item {
    id: root

    property string path
    property bool round: false
    property bool sound: false

    VideoOutput {
        id: output
        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectCrop
    }
    MediaPlayer {
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: root.sound ? speaker : null
        loops: root.sound ? 1 : MediaPlayer.Infinite
        Component.onCompleted: play()
    }
    AudioOutput { id: speaker }
}
