import QtQuick
import WhatsLight

// Voice messages as text: the models, and the language of those that cannot hear it by themselves
Column {
    id: page

    readonly property var speech: Core.state.speech

    // What it is for, and that nothing leaves the computer
    Rectangle {
        x: 20
        width: parent.width - 40
        height: note.height + 28
        radius: 12
        color: Theme.surfaceEmphasized
        Icon { x: 14; y: 14; iconName: "transcribe"; color: Theme.contentDim }
        Paragraph {
            id: note
            x: 52
            y: 14
            width: parent.width - x - 16
            text: qsTr("Move the pointer over a voice message and click the button beside it. The text is made on this computer and never sent anywhere.")
            size: 14
            dim: true
        }
    }

    SettingRow {
        iconName: "mic"
        title: qsTr("Transcribe automatically")
        text: !page.speech.ready ? qsTr("Download the speech model below to get started")
              : !Ui.settings.auto_audio ? qsTr("Turn on audio downloads in Storage for new voice messages")
              : qsTr("Turn new voice messages into text as they arrive")
        toggles: true
        on: Ui.settings.auto_transcribe
        onClicked: Ui.set("auto_transcribe", !on)
    }

    SettingTitle { line: false; text: qsTr("Speech model") }
    Repeater {
        model: page.speech.models
        SettingRow {
            required property var modelData
            readonly property bool loading: modelData.percent !== null
            // Handy keeps the same file in a place where others find it. That one is not ours to delete.
            readonly property bool shared: modelData.handy && !modelData.own
            choice: page.speech.models.length > 1
            iconName: "transcribe"
            on: page.speech.model === modelData.id
            title: modelData.name
            text: modelData.text + "\n" + (loading ? qsTr("Downloading, %1 % of %2").arg(modelData.percent).arg(modelData.size)
                                           : shared ? qsTr("Shared with Handy, nothing to download")
                                           : modelData.own && modelData.handy ? qsTr("Downloaded, %1. Handy has it as well, so this copy can go.").arg(modelData.size)
                                           : modelData.own ? qsTr("Downloaded, %1").arg(modelData.size) : modelData.size)
            progress: loading ? modelData.percent / 100 : -1
            action: loading ? qsTr("Stop download") : shared ? "" : modelData.own ? qsTr("Delete from this computer") : qsTr("Download %1").arg(modelData.size)
            actionIcon: loading ? "close" : shared ? "" : modelData.own ? "delete" : "download"
            onClicked: Ui.set("speech_model", modelData.id)
            onActed: loading ? Core.send({ do: "cancel_model" }) : Core.send({ do: modelData.own ? "delete_model" : "load_model", model: modelData.id })
        }
    }
    SettingRow {
        visible: page.speech.models.some(model => !model.own && !model.handy && model.percent === null)
        iconName: "link"
        title: qsTr("Do you dictate with Handy?")
        text: qsTr("WhatsLight shares its model, so there is nothing to download")
        arrow: true
        onClicked: Core.send({ do: "open_link", link: "https://handy.computer" })
    }

    SettingRow {
        // Of the processor and the graphics cards, which the helper only tells after a moment
        readonly property var devices: [{ key: "", label: qsTr("Automatic") }]
            .concat((page.speech.cards || []).map(card => ({ key: card.id, label: card.name })))
            .concat([{ key: "cpu", label: qsTr("Processor") }])
        readonly property var chosen: devices.find(device => device.key === Ui.settings.speech_device)
        iconName: "chip"
        title: qsTr("Runs on")
        text: qsTr("A graphics card is faster than the processor")
        value: chosen ? chosen.label : page.speech.cards ? devices[0].label : ""
        arrow: true
        onClicked: Ui.dialog("choose", { title: title, chosen: chosen ? chosen.key : "", choices: devices, run: key => Ui.set("speech_device", key) })
        Component.onCompleted: Core.send({ do: "find_cards" })
    }
    SettingRow {
        readonly property var times: ({ 0: qsTr("Right away"), 1: qsTr("1 minute"), 3: qsTr("3 minutes"), 5: qsTr("5 minutes"), 10: qsTr("10 minutes"),
                                        30: qsTr("30 minutes"), 60: qsTr("1 hour"), "-1": qsTr("Never") })
        iconName: "schedule"
        title: qsTr("Unload the model")
        text: qsTr("After this time without use")
        value: times[Ui.settings.speech_unload] || ""
        arrow: true
        onClicked: Ui.dialog("choose", {
            title: title, chosen: String(Ui.settings.speech_unload),
            choices: Object.keys(times).map(key => ({ key: key, label: times[key] })),
            run: key => Ui.set("speech_unload", Number(key))
        })
    }

    SettingTitle { visible: page.speech.kept > 0; text: qsTr("Transcripts") }
    SettingRow {
        visible: page.speech.kept > 0
        iconName: "delete"
        danger: true
        title: qsTr("Delete all transcripts")
        text: qsTr("%n on this computer, the voice messages stay", "1 on this computer, the voice message stays", page.speech.kept || 0)
        onClicked: Core.send({ do: "forget_transcripts" })
    }
}
