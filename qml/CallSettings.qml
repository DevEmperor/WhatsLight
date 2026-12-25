import QtQuick
import QtMultimedia
import WhatsLight

// Devices for calls and voice messages with a way to try them, and what happens around a call
Column {
    id: page

    readonly property var settings: Core.state.settings
    readonly property var devices: Core.state.devices || ({ microphones: [], speakers: [], cameras: [] })
    readonly property var chosen: settings.devices || ({})
    readonly property var test: Core.state.voice ? Core.state.voice.test || null : null
    property bool cameraOn: false

    Component.onDestruction: Core.send({ do: "stop_test" })

    component Section: Label {
        x: 26
        topPadding: 18
        bottomPadding: 6
        size: 14
        strong: true
        color: Theme.link
    }
    component Device: SettingRow {
        id: device
        property string kind
        property var list: []
        readonly property string current: page.chosen[kind] || ""
        text: current ? page.chosen[kind + "_name"] || current : qsTr("System default")
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: current,
            choices: [{ key: "", label: qsTr("System default") }].concat(list.map(entry => ({ key: entry.id, label: entry.name }))),
            run: key => {
                const entry = device.list.find(entry => entry.id === key)
                Core.send({ do: "call_device", kind: device.kind, id: entry ? entry.id : undefined, name: entry ? entry.name : undefined })
            }
        })
    }
    component Try: PushButton { x: 70; height: 36; outlined: true }

    Section { text: qsTr("Devices"); topPadding: 8 }
    Device { iconName: "mic"; title: qsTr("Microphone"); kind: "microphone"; list: page.devices.microphones }
    Row {
        x: 70
        width: parent.width - 96
        height: 44
        spacing: 16
        Try {
            id: tryMicrophone
            x: 0
            text: page.test && page.test.listening ? qsTr("Say something…") : page.test && page.test.microphone ? qsTr("Playing…") : qsTr("Test microphone")
            onClicked: Core.send({ do: page.test ? "stop_test" : "test_microphone" })
        }
        Rectangle {
            anchors { verticalCenter: tryMicrophone.verticalCenter }
            width: parent.width - tryMicrophone.width - 16
            height: 6
            radius: 3
            visible: !!page.test && page.test.listening
            color: Theme.divider
            Rectangle {
                width: parent.width * Math.min(1, Math.sqrt(page.test ? page.test.level : 0) * 1.4)
                height: parent.height
                radius: 3
                color: Theme.accent
                Behavior on width { NumberAnimation { duration: 90 } }
            }
        }
    }
    Device { iconName: "speaker"; title: qsTr("Speaker"); kind: "speaker"; list: page.devices.speakers }
    Item {
        width: parent.width
        height: 44
        Try { text: qsTr("Test speaker"); enabled: !page.test; onClicked: Core.send({ do: "test_speaker" }) }
    }
    Device { iconName: "camera"; title: qsTr("Camera"); kind: "camera"; list: page.devices.cameras }
    Item {
        width: parent.width
        height: 44
        Try { text: page.cameraOn ? qsTr("Turn camera off") : qsTr("Test camera"); onClicked: page.cameraOn = !page.cameraOn }
    }
    // The camera is only on while its picture is wanted
    Loader {
        x: 26
        active: page.cameraOn
        visible: active
        sourceComponent: Rectangle {
            width: page.width - 52
            height: width * 9 / 16
            radius: 12
            color: "black"
            clip: true
            MediaDevices { id: cameras }
            CaptureSession {
                videoOutput: output
                camera: Camera {
                    active: Desktop.real
                    cameraDevice: cameras.videoInputs.find(device => device.description === page.chosen.camera_name) || cameras.defaultVideoInput
                }
            }
            VideoOutput { id: output; anchors.fill: parent; fillMode: VideoOutput.PreserveAspectCrop; transform: Scale { origin.x: output.width / 2; xScale: -1 } }
            Label { anchors.centerIn: parent; visible: !Desktop.real || !cameras.videoInputs.length; text: qsTr("No camera found"); size: 15; color: "white" }
        }
    }

    Section { text: qsTr("During a call") }
    SettingRow { title: qsTr("Noise suppression"); text: qsTr("Filters out steady noise around your microphone"); toggles: true; on: page.settings.noise_suppression; onClicked: Ui.set("noise_suppression", !on) }
    SettingRow { title: qsTr("Pause music"); text: qsTr("Players stop while you talk and go on afterwards"); toggles: true; on: page.settings.pause_media; onClicked: Ui.set("pause_media", !on) }
    SettingRow { title: qsTr("Always in front"); text: qsTr("The call stays above all other windows"); toggles: true; on: page.settings.call_on_top; onClicked: Ui.set("call_on_top", !on) }

    Section { text: qsTr("Incoming calls") }
    SettingRow { title: qsTr("Ringtone"); toggles: true; on: page.settings.ringtone; onClicked: Ui.set("ringtone", !on) }
    SettingRow { title: qsTr("Notifications"); text: qsTr("With buttons to accept and decline"); toggles: true; on: page.settings.notify_calls; onClicked: Ui.set("notify_calls", !on) }
    SettingRow { title: qsTr("Silence unknown callers"); text: qsTr("Calls of people who are not in your contacts do not ring here. You still see them on the calls page."); toggles: true; on: page.settings.silence_unknown; onClicked: Ui.set("silence_unknown", !on) }
}
