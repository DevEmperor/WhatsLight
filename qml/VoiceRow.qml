import QtQuick
import WhatsLight

// Voice message, or an audio file with its length
Bubble {
    id: row

    readonly property bool file: message.kind === MessageKind.Audio
    readonly property var playing: {
        const voice = Core.state.voice
        return voice && voice.playing && voice.playing.message === message.messageId ? voice.playing : null
    }
    readonly property bool running: playing !== null && (playing.state === "playing" || playing.state === "loading")
    readonly property real progress: playing && playing.total > 0 ? playing.position / playing.total : 0
    readonly property bool here: message.media.length > 0
    readonly property bool transcribing: message.extra.transcribing !== undefined
    readonly property bool written: message.extra.transcript !== undefined
    readonly property string transcript: transcribing ? qsTr("Transcribing") + (message.extra.transcribing ? " " + message.extra.transcribing + " %" : "…")
                                       : message.extra.transcript || (written ? qsTr("No words recognized") : "")

    canTranscribe: !written && !transcribing && !!Core.state.speech && Core.state.speech.available
    paddingTop: 6
    paddingRight: 6
    paddingBottom: 6
    paddingLeft: 6
    metaBottom: 4
    metaRight: message.outgoing || transcript ? 7 : 85
    contentWidth: Math.min(maximumContentWidth, 324)
    contentHeight: 55 + (transcript ? words.implicitHeight + 24 : 0)

    // A message that rests starts first and jumps as soon as it plays
    property real jump: -1
    function playFrom(seconds) {
        jump = seconds
        if (!playing || playing.state !== "playing")
            Core.send({ do: "play", message: message.messageId })
        goThere()
    }
    function goThere() {
        if (jump < 0 || !playing || !(playing.total > 0))
            return
        Core.send({ do: "seek", message: message.messageId, to: Math.min(0.999, jump * 1000 / playing.total) })
        jump = -1
    }
    onPlayingChanged: goThere()

    function want() {
        if (message.messageId && !message.media && message.mediaState === "")
            Core.send({ do: "want", message: message.messageId })
    }
    Component.onCompleted: want()
    Connections { target: row.message; function onChanged() { row.want() } }

    Item {
        id: avatar
        // The picture is on the outer side of the bubble
        x: row.message.outgoing ? 4 : parent.width - width - 4
        width: 55
        height: 55

        Avatar {
            anchors.fill: parent
            size: 55
            visible: !row.file && !row.running
            person: row.file ? "" : row.message.sender
        }
        Rectangle {
            anchors.fill: parent
            radius: 28
            visible: row.file
            color: "#ff8a3c"
            Icon { anchors.centerIn: parent; iconName: "headphones"; size: 28; color: "white" }
        }
        // The speed takes the place of the picture while it plays
        Rectangle {
            anchors.centerIn: parent
            visible: !row.file && row.running
            width: 46
            height: 26
            radius: 13
            color: Theme.dark ? Qt.rgba(1, 1, 1, 0.2) : Qt.rgba(0, 0, 0, 0.35)
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Speed")
            Accessible.onPressAction: Core.send({ do: "speed" })
            Label {
                anchors.centerIn: parent
                text: (Core.state.voice ? Core.state.voice.speed : 1) + "×"
                size: 13
                strong: true
                color: "white"
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "speed" }) }
        }
    }
    Icon {
        x: row.message.outgoing ? avatar.x + 41 : avatar.x - 6
        y: 34
        visible: !row.file && !row.running
        iconName: "mic-badge"
        size: 20
        color: row.message.played ? Theme.read : row.message.outgoing ? Theme.contentDim : Theme.accent
    }
    Item {
        id: player
        x: row.message.outgoing ? 71 : 4
        width: parent.width - 55 - 24
        height: 55

        Icon {
            y: 10
            visible: row.here
            iconName: row.running ? "pause" : "play"
            size: 34
            Accessible.role: Accessible.Button
            Accessible.name: row.running ? qsTr("Pause") : qsTr("Play")
            Accessible.onPressAction: play()
            function play() { row.jump = -1; Core.send({ do: "play", message: row.message.messageId }) }
            TapHandler { onTapped: parent.play() }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
        }
        TransferButton {
            x: -7
            y: 3
            here: row.here
            onPicture: false
            state_: row.message.mediaState
            percent: row.message.percent
            onDownload: Core.send({ do: "download", message: row.message.messageId })
        }
        Waveform {
            id: bars
            x: 46
            y: 13
            width: parent.width - 52
            height: 28
            visible: !row.file
            samples: row.message.waveform
            progress: row.progress
            color: Theme.dark ? Qt.rgba(1, 1, 1, 0.35) : Qt.rgba(0, 0, 0, 0.25)
            playedColor: row.message.played ? Theme.read : Theme.contentDim
        }
        Rectangle {
            x: 46
            y: 25
            width: parent.width - 52
            height: 3
            radius: 1.5
            visible: row.file
            color: Theme.dark ? Qt.rgba(1, 1, 1, 0.35) : Qt.rgba(0, 0, 0, 0.25)
            Rectangle { width: parent.width * row.progress; height: 3; radius: 1.5; color: Theme.accent }
        }
        Rectangle {
            x: bars.x + bars.width * row.progress - 6
            y: 21
            width: 12
            height: 12
            radius: 6
            visible: row.here
            color: row.message.played || row.message.outgoing ? Theme.read : Theme.accent
        }
        MouseArea {
            x: bars.x
            width: bars.width
            height: 42
            enabled: row.playing !== null
            cursorShape: enabled ? Qt.PointingHandCursor : Qt.ArrowCursor
            onPressed: mouse => seek(mouse.x)
            onPositionChanged: mouse => seek(mouse.x)
            function seek(x) {
                Core.send({ do: "seek", message: row.message.messageId, to: Math.max(0, Math.min(1, x / width)) })
            }
        }
        Text {
            x: 46
            y: 42
            text: Ui.clock(row.playing ? row.playing.position / 1000 : row.message.duration)
            color: Theme.contentDim
            font.pointSize: Theme.metaSize
            renderType: Text.NativeRendering
        }
    }
    Transcript {
        id: words
        x: 6
        y: 62
        width: parent.width - 12
        height: implicitHeight
        visible: row.transcript !== ""
        message: row.message.messageId
        text: row.transcript
        times: row.message.extra.times || []
        working: row.transcribing || !row.message.extra.transcript
        onWordClicked: seconds => row.playFrom(seconds)
    }
}
