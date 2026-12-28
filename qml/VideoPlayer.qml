import QtQuick
import QtMultimedia
import WhatsLight

// Video with controls
Item {
    id: root

    property string path
    // In the corner of the window there is only room for the most important ones
    property bool small: false
    property bool full: false
    property real radius: 0
    property real start: 0
    readonly property bool playing: player.playing
    readonly property alias position: player.position
    signal fullRequested()
    signal cornerRequested()

    Accessible.role: Accessible.Graphic
    Accessible.name: qsTr("Video")

    function toggle() { player.playing ? player.pause() : player.play() }
    function jump(seconds) { player.position = Math.max(0, Math.min(player.duration, player.position + seconds * 1000)) }
    function louder(by) { Ui.volume = Math.max(0, Math.min(1, Ui.volume + by)) }

    MediaPlayer {
        id: player
        property bool started: false
        source: root.path ? "file://" + encodeURI(root.path).replace(/#/g, "%23").replace(/\?/g, "%3F") : ""
        videoOutput: output
        audioOutput: AudioOutput { id: speaker; volume: Ui.volume * Ui.volume }
        Component.onCompleted: play()
        onMediaStatusChanged: {
            if (!started && (mediaStatus === MediaPlayer.LoadedMedia || mediaStatus === MediaPlayer.BufferedMedia)) {
                started = true
                if (root.start > 0)
                    position = root.start
            } else if (mediaStatus === MediaPlayer.EndOfMedia) {
                // The first picture instead of a black one
                position = 0
                pause()
            }
        }
    }
    Rounded {
        anchors.fill: parent
        radius: root.radius
        VideoOutput { id: output; anchors.fill: parent }
        VideoStart { path: root.path; output: output }
    }
    HoverHandler {
        id: hover
        property bool resting: false
        onPointChanged: { resting = false; rest.restart() }
        cursorShape: root.full && resting && player.playing ? Qt.BlankCursor : Qt.ArrowCursor
    }
    Timer { id: rest; interval: 2500; onTriggered: hover.resting = true }
    TapHandler {
        onSingleTapped: root.toggle()
        onDoubleTapped: if (!root.small) root.fullRequested()
        exclusiveSignals: TapHandler.SingleTap | TapHandler.DoubleTap
    }

    Label { anchors.centerIn: parent; visible: player.error !== MediaPlayer.NoError; text: qsTr("This video can't be played"); size: 15; dim: true }

    Rectangle {
        id: panel
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: root.small ? 6 : 14 }
        height: root.small ? 38 : 46
        radius: height / 2
        color: Qt.rgba(0, 0, 0, 0.55)
        visible: hover.hovered && !(root.full && hover.resting) || !player.playing

        IconButton { id: button; x: 4; width: parent.height - 6; height: width; anchors.verticalCenter: parent.verticalCenter; iconName: player.playing ? "pause" : "play"; tint: "white"; Accessible.name: player.playing ? qsTr("Pause") : qsTr("Play"); onClicked: root.toggle() }
        Label { id: time; x: button.width + 12; anchors.verticalCenter: parent.verticalCenter; text: Ui.clock(player.position / 1000) + (root.small ? "" : " / " + Ui.clock(player.duration / 1000)); size: 13; color: "white" }
        Item {
            id: track
            anchors { left: time.right; leftMargin: 16; right: tools.left; rightMargin: root.small ? 16 : 10; verticalCenter: parent.verticalCenter }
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
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
            visible: !root.small
            width: visible ? implicitWidth : 0
            Item {
                width: 78
                height: 40
                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 8; height: 4; radius: 2; color: Qt.rgba(1, 1, 1, 0.35) }
                Rectangle { anchors.verticalCenter: parent.verticalCenter; width: speaker.muted ? 0 : (parent.width - 8) * Ui.volume; height: 4; radius: 2; color: "white" }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onPressed: mouse => move(mouse.x)
                    onPositionChanged: mouse => move(mouse.x)
                    onWheel: wheel => root.louder(wheel.angleDelta.y > 0 ? 0.05 : -0.05)
                    function move(x) { speaker.muted = false; Ui.volume = Math.max(0, Math.min(1, x / (width - 8))) }
                }
            }
            IconButton { iconName: speaker.muted || Ui.volume === 0 ? "speaker-off" : "speaker"; tint: "white"; hint: speaker.muted ? qsTr("Turn sound on") : qsTr("Turn sound off"); onClicked: speaker.muted = !speaker.muted }
            Item {
                width: 48
                height: 40
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Speed")
                CentredLabel { text: player.playbackRate + "×"; size: 14; strong: true; color: "white" }
                HoverHandler { id: speedHover; cursorShape: Qt.PointingHandCursor }
                Hint { text: qsTr("Speed"); shown: speedHover.hovered; y: -height - 4 }
                TapHandler {
                    gesturePolicy: TapHandler.WithinBounds
                    onTapped: {
                        const speeds = [1, 1.25, 1.5, 2, 0.5]
                        player.playbackRate = speeds[(speeds.indexOf(player.playbackRate) + 1) % speeds.length]
                    }
                }
            }
            IconButton { visible: !root.full; iconName: "picture-in-picture"; tint: "white"; hint: qsTr("Picture in picture"); onClicked: root.cornerRequested() }
            IconButton { iconName: "fullscreen"; tint: "white"; hint: root.full ? qsTr("Leave full screen") : qsTr("Full screen"); onClicked: root.fullRequested() }
        }
    }
}
