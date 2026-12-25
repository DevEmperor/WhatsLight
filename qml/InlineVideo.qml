import QtQuick
import QtQuick.Effects
import QtMultimedia
import WhatsLight

// Plays a GIF, the clip of a photo or a round video message in place
Item {
    id: root

    property string path
    property bool round: false
    property bool sound: false
    property bool once: sound
    signal finished()

    // The row was put away, because another chat was opened or it is far off the screen
    onVisibleChanged: if (!visible) finished()

    VideoOutput {
        id: output
        anchors.fill: parent
        fillMode: VideoOutput.PreserveAspectCrop
        visible: !root.round
        layer.enabled: root.round
    }
    Item {
        id: circle
        anchors.fill: parent
        visible: false
        layer.enabled: root.round
        Rectangle { anchors.fill: parent; radius: width / 2 }
    }
    MultiEffect {
        anchors.fill: parent
        visible: root.round
        source: root.round ? output : null
        maskEnabled: true
        maskSource: circle
    }
    MediaPlayer {
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: root.sound && Desktop.real ? speaker : null
        loops: root.once ? 1 : MediaPlayer.Infinite
        onMediaStatusChanged: if (root.once && mediaStatus === MediaPlayer.EndOfMedia) root.finished()
        Component.onCompleted: play()
    }
    AudioOutput { id: speaker }
}
