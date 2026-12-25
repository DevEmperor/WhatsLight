import QtQuick
import QtMultimedia
import WhatsLight

// Video with controls
Item {
    id: root

    property string path

    function toggle() { player.playing ? player.pause() : player.play() }

    MediaPlayer {
        id: player
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: AudioOutput { id: speaker }
        Component.onCompleted: play()
    }
    VideoOutput { id: output; anchors.fill: parent }
    HoverHandler { id: hover }
    TapHandler { onTapped: root.toggle() }

    Label { anchors.centerIn: parent; visible: player.error !== MediaPlayer.NoError; text: qsTr("This video can't be played"); size: 15; dim: true }

    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 14 }
        height: 46
        radius: 23
        color: Qt.rgba(0, 0, 0, 0.55)
        visible: hover.hovered || !player.playing
        IconButton { x: 4; anchors.verticalCenter: parent.verticalCenter; iconName: player.playing ? "pause" : "play"; tint: "white"; onClicked: root.toggle() }
        Label { id: time; x: 52; anchors.verticalCenter: parent.verticalCenter; text: Ui.clock(player.position / 1000) + " / " + Ui.clock(player.duration / 1000); size: 13; color: "white" }
        Item {
            id: track
            anchors { left: time.right; leftMargin: 16; right: volume.left; rightMargin: 10; verticalCenter: parent.verticalCenter }
            height: 24
            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: 4; radius: 2; color: Qt.rgba(1, 1, 1, 0.35) }
            Rectangle { anchors.verticalCenter: parent.verticalCenter; width: player.duration > 0 ? parent.width * player.position / player.duration : 0; height: 4; radius: 2; color: Theme.accent }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onPressed: mouse => move(mouse.x)
                onPositionChanged: mouse => move(mouse.x)
                function move(x) { player.position = Math.max(0, Math.min(1, x / width)) * player.duration }
            }
        }
        IconButton { id: volume; anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter } iconName: speaker.muted ? "speaker-off" : "speaker"; tint: "white"; onClicked: speaker.muted = !speaker.muted }
    }
}
