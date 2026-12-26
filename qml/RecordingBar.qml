import QtQuick
import WhatsLight

// Length and loudness while a voice message is recorded. Paused, it can be listened to before it goes out.
Item {
    id: bar

    property var recording: null
    property bool once: false
    property bool status: false // no view once there
    readonly property bool paused: !!recording && recording.paused

    height: 40
    onVisibleChanged: once = false

    IconButton {
        id: cancel
        iconName: "delete"
        tint: Theme.contentDim
        hint: qsTr("Delete")
        onClicked: Core.send({ do: "cancel_recording" })
    }
    Rectangle {
        id: dot
        anchors { left: cancel.right; leftMargin: 14; verticalCenter: parent.verticalCenter }
        width: 10
        height: 10
        radius: 5
        visible: !bar.paused
        color: Theme.negative
        SequentialAnimation on opacity {
            running: bar.visible && !bar.paused
            loops: Animation.Infinite
            NumberAnimation { to: 0.2; duration: 500 }
            NumberAnimation { to: 1; duration: 500 }
        }
    }
    IconButton {
        anchors { left: cancel.right; verticalCenter: parent.verticalCenter }
        visible: bar.paused
        iconName: bar.recording && bar.recording.playing ? "pause" : "play"
        tint: Theme.contentDim
        hint: bar.recording && bar.recording.playing ? qsTr("Pause") : qsTr("Listen")
        onClicked: Core.send({ do: "hear_recording" })
    }
    Label {
        id: time
        anchors { left: dot.right; leftMargin: 16; verticalCenter: parent.verticalCenter }
        width: 48
        text: bar.recording ? (bar.recording.ready ? Ui.clock(bar.recording.seconds) : "…") : ""
        size: 15
    }
    Item {
        id: wave
        anchors { left: time.right; leftMargin: 10; right: buttons.left; rightMargin: 12; verticalCenter: parent.verticalCenter }
        height: 30
        clip: true
        Row {
            id: levels
            readonly property real step: bar.paused && bar.recording.levels.length ? Math.min(5, wave.width / bar.recording.levels.length) : 5
            x: bar.paused ? 0 : wave.width - width
            anchors.verticalCenter: parent.verticalCenter
            height: parent.height
            Repeater {
                model: bar.recording ? bar.recording.levels : []
                Item {
                    id: level
                    required property int modelData
                    required property int index
                    width: levels.step
                    height: levels.height
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(1, levels.step - 2)
                        height: Math.max(3, levels.height * Math.min(1, Math.sqrt(level.modelData / 100) * 1.5))
                        radius: width / 2
                        color: bar.paused && bar.recording && level.index < bar.recording.heard * bar.recording.levels.length ? Theme.accent : Theme.contentDim
                    }
                }
            }
        }
        MouseArea {
            anchors.fill: parent
            enabled: bar.paused
            cursorShape: Qt.PointingHandCursor
            onPressed: mouse => Core.send({ do: "hear_recording", to: mouse.x / Math.max(1, levels.width) })
        }
    }
    Row {
        id: buttons
        anchors.right: parent.right
        IconButton {
            iconName: bar.paused ? "mic" : "pause"
            tint: Theme.negative
            hint: bar.paused ? qsTr("Go on recording") : qsTr("Pause")
            onClicked: Core.send({ do: "pause_recording" })
        }
        IconButton {
            visible: !bar.status
            iconName: "view-once"
            tint: bar.once ? Theme.accent : Theme.contentDim
            hint: bar.once ? qsTr("Can be played once") : qsTr("Play once")
            onClicked: bar.once = !bar.once
        }
    }
}
