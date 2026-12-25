import QtQuick
import WhatsLight

// Records a voice message for the status
Dialog {
    id: dialog

    property var given: ({})
    readonly property var recording: Core.state.voice && Core.state.voice.recording && Core.state.voice.recording.chat === "status" ? Core.state.voice.recording : null
    property bool posted: false

    title: qsTr("Voice status")
    confirm: qsTr("Post")
    ready: recording !== null
    onOpened: Core.send({ do: "record_status" })
    onConfirmed: { posted = true; Core.send({ do: "send_recording", background: colours.number }) }
    onClosed: if (!posted) Core.send({ do: "cancel_recording" })

    // Deleted in the bar
    onRecordingChanged: if (recording) started = true; else if (started && !posted) close()
    property bool started: false

    Rectangle {
        width: parent.width
        height: 160
        radius: 16
        color: colours.colour
        Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 34; iconName: "mic-filled"; size: 40; color: "white" }
        Label { anchors.horizontalCenter: parent.horizontalCenter; y: 96; text: dialog.recording ? Ui.clock(dialog.recording.seconds) : "0:00"; size: 24; color: "white" }
    }
    RecordingBar { width: parent.width; recording: dialog.recording; status: true }
    ColourRow { id: colours; anchors.horizontalCenter: parent.horizontalCenter; topPadding: 6 }
    AudienceNote { anchors.horizontalCenter: parent.horizontalCenter; topPadding: 8 }
}
