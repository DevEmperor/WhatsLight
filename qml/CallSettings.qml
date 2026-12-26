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
    readonly property bool hears: !!test && !!test.microphone
    property bool cameraOn: false

    Component.onDestruction: Core.send({ do: "stop_test" })

    // The button at the right tries it
    component Device: SettingRow {
        id: device
        property string kind
        property var list: []
        readonly property string current: page.chosen[kind] || ""
        readonly property string name: current ? page.chosen[kind + "_name"] || current : qsTr("System default")
        text: name
        arrow: true
        action: qsTr("Test")
        onClicked: Ui.dialog("choose", {
            title: title, chosen: current,
            choices: [{ key: "", label: qsTr("System default") }].concat(list.map(entry => ({ key: entry.id, label: entry.name }))),
            run: key => {
                const entry = device.list.find(entry => entry.id === key)
                Core.send({ do: "call_device", kind: device.kind, id: entry ? entry.id : undefined, name: entry ? entry.name : undefined })
            }
        })
    }

    SettingTitle { text: qsTr("Devices") }
    Device {
        iconName: "mic"
        title: qsTr("Microphone")
        kind: "microphone"
        list: page.devices.microphones
        text: !page.hears ? name : page.test.listening ? qsTr("Say something, you hear it afterwards") : qsTr("This is what others hear")
        progress: page.hears && page.test.listening ? Math.sqrt(page.test.level) * 1.4 : -1
        action: page.hears ? qsTr("Stop") : qsTr("Test")
        actionReady: !page.test || page.hears
        onActed: Core.send({ do: page.test ? "stop_test" : "test_microphone" })
    }
    Device { iconName: "speaker"; title: qsTr("Speaker"); kind: "speaker"; list: page.devices.speakers; actionReady: !page.test; onActed: Core.send({ do: "test_speaker" }) }
    Device {
        iconName: "camera"
        title: qsTr("Camera")
        kind: "camera"
        list: page.devices.cameras
        action: page.cameraOn ? qsTr("Turn off") : qsTr("Test")
        onActed: page.cameraOn = !page.cameraOn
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
            MediaDevices { id: cameras }
            CaptureSession {
                videoOutput: output
                camera: Camera {
                    active: Desktop.real
                    cameraDevice: cameras.videoInputs.find(device => device.description === page.chosen.camera_name) || cameras.defaultVideoInput
                }
            }
            Rounded {
                anchors.fill: parent
                radius: 12
                VideoOutput { id: output; anchors.fill: parent; fillMode: VideoOutput.PreserveAspectCrop; transform: Scale { origin.x: output.width / 2; xScale: -1 } }
            }
            Label { anchors.centerIn: parent; visible: !Desktop.real || !cameras.videoInputs.length; text: qsTr("No camera found"); size: 15; color: "white" }
        }
    }

    SettingTitle { text: qsTr("During a call") }
    SettingRow { iconName: "noise"; title: qsTr("Noise suppression"); text: qsTr("Filters out steady noise around your microphone"); toggles: true; on: page.settings.noise_suppression; onClicked: Ui.set("noise_suppression", !on) }
    SettingRow { iconName: "pause"; title: qsTr("Pause other players"); text: qsTr("Music and videos stop during calls and voice messages and go on afterwards"); toggles: true; on: page.settings.pause_media; onClicked: Ui.set("pause_media", !on) }
    SettingRow { iconName: "picture-in-picture"; title: qsTr("Always in front"); text: qsTr("The call stays above all other windows"); toggles: true; on: page.settings.call_on_top; onClicked: Ui.set("call_on_top", !on) }

    SettingTitle { text: qsTr("Incoming calls") }
    SettingRow { iconName: "music"; title: qsTr("Ringtone"); toggles: true; on: page.settings.ringtone; onClicked: Ui.set("ringtone", !on) }
    SettingRow { iconName: "notifications"; title: qsTr("Notifications"); text: qsTr("With buttons to accept and decline"); toggles: true; on: page.settings.notify_calls; onClicked: Ui.set("notify_calls", !on) }
    SettingRow { iconName: "mute"; title: qsTr("Silence unknown callers"); text: qsTr("Calls of people who are not in your contacts do not ring here. You still see them on the calls page."); toggles: true; on: page.settings.silence_unknown; onClicked: Ui.set("silence_unknown", !on) }
}
