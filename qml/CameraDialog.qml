import QtQuick
import QtMultimedia
import WhatsLight

// Takes a photo or a video for the open chat. The camera is only on while this is open.
Dialog {
    id: dialog

    property var given: ({}) // {chosen(path)} gets the photo instead of the chat
    readonly property bool there: Desktop.real && devices.videoInputs.length > 0
    readonly property bool recording: recorder.recorderState === MediaRecorder.RecordingState
    property string kind: "photo" // "photo", "video" or "note" for a round video message
    readonly property bool film: kind !== "photo"
    property string error

    function take() {
        error = ""
        if (!film)
            return shot.captureToFile(Desktop.newFile("Image", "jpg"))
        if (recording)
            return recorder.stop()
        recorder.outputLocation = "file://" + encodeURI(Desktop.newFile("Video", "mp4"))
        recorder.record()
    }
    function done(path) {
        close()
        if (kind === "note") {
            Desktop.sendFiles({ do: "send_files", pane: Core.pane, account: Ui.account, chat: Ui.chat.id, files: [{ path: path, note: true }], reply: Ui.reply ? { id: Ui.reply.id } : undefined })
            Ui.reply = null
        } else {
            given.chosen ? given.chosen(path) : Ui.filesRequested([path], false)
        }
    }

    title: qsTr("Camera")
    wide: 720
    cancel: ""
    closePolicy: recording ? Dialog.NoAutoClose : Dialog.CloseOnEscape
    onOpened: if (there) camera.start()
    onClosed: camera.stop()

    MediaDevices { id: devices }
    CaptureSession {
        videoOutput: view
        camera: Camera {
            id: camera
            onErrorOccurred: (error, text) => dialog.error = text
        }
        audioInput: dialog.film && dialog.there ? microphone : null
        imageCapture: ImageCapture {
            id: shot
            onImageSaved: (id, path) => dialog.done(path.replace(/^file:\/\//, ""))
            onErrorOccurred: (id, error, text) => dialog.error = text
        }
        recorder: MediaRecorder {
            id: recorder
            mediaFormat { fileFormat: MediaFormat.MPEG4; videoCodec: MediaFormat.VideoCodec.H264; audioCodec: MediaFormat.AudioCodec.AAC }
            quality: MediaRecorder.HighQuality
            onDurationChanged: if (dialog.kind === "note" && duration >= 60000) stop()
            onRecorderStateChanged: if (recorderState === MediaRecorder.StoppedState && dialog.visible && duration > 300) dialog.done(decodeURI(actualLocation.toString().replace(/^file:\/\//, "")))
            onErrorOccurred: (error, text) => dialog.error = text
        }
    }
    AudioInput { id: microphone }

    Rectangle {
        width: parent.width
        height: Math.min(width * 9 / 16, (dialog.parent ? dialog.parent.height : 700) - 260)
        radius: 12
        color: "black"
        Rounded {
            anchors.fill: parent
            radius: 12
            VideoOutput { id: view; anchors.fill: parent; visible: dialog.there }
            // Only the circle reaches the other side
            Rectangle {
                anchors.centerIn: parent
                visible: dialog.kind === "note"
                width: parent.height + 600
                height: width
                radius: width / 2
                color: "transparent"
                border { width: 300; color: Qt.rgba(0, 0, 0, 0.6) }
            }
        }
        Column {
            anchors.centerIn: parent
            visible: !dialog.there || !!dialog.error
            spacing: 12
            Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: "video-off"; size: 48; color: "white" }
            Label { text: dialog.error || qsTr("No camera found"); size: 15; color: "white" }
        }
        Rectangle {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 12 }
            visible: dialog.recording
            width: 76
            height: 28
            radius: 14
            color: Theme.negative
            Label { anchors.centerIn: parent; text: Ui.clock(recorder.duration / 1000); size: 14; color: "white" }
        }
    }
    Item {
        width: parent.width
        height: 76
        Row {
            anchors { left: parent.left; verticalCenter: parent.verticalCenter }
            spacing: 8
            enabled: !dialog.recording
            FilterChip { text: qsTr("Photo"); chosen: dialog.kind === "photo"; onClicked: dialog.kind = "photo" }
            FilterChip { visible: !dialog.given.chosen; text: qsTr("Video"); chosen: dialog.kind === "video"; onClicked: dialog.kind = "video" }
            FilterChip { visible: !dialog.given.chosen; text: qsTr("Video message"); chosen: dialog.kind === "note"; onClicked: dialog.kind = "note" }
        }
        IconButton {
            anchors.centerIn: parent
            width: 60
            height: 60
            enabled: dialog.there && !dialog.error
            fill: dialog.film ? Theme.negative : Theme.accent
            tint: "white"
            iconName: dialog.recording ? "box" : dialog.film ? "video-filled" : "camera-filled"
            iconSize: 28
            hint: dialog.recording ? qsTr("Stop") : dialog.film ? qsTr("Record video") : qsTr("Take photo")
            onClicked: dialog.take()
        }
        IconButton {
            id: other
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            visible: dialog.there && devices.videoInputs.length > 1
            enabled: !dialog.recording
            iconName: "tune"
            hint: qsTr("Choose camera")
            onClicked: Ui.menu(devices.videoInputs.map(device => ({
                icon: camera.cameraDevice.id === device.id ? "check" : "", text: device.description, run: () => camera.cameraDevice = device
            })), other, 0, 0)
        }
    }
}
