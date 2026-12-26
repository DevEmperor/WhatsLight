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

    SettingTitle { line: false; text: qsTr("Speech model") }
    Repeater {
        model: page.speech.models
        SettingRow {
            required property var modelData
            readonly property bool loading: modelData.percent !== null
            choice: true
            on: page.speech.model === modelData.id
            title: modelData.name
            text: modelData.text + "\n" + (loading ? qsTr("Downloading, %1 % of %2").arg(modelData.percent).arg(modelData.size)
                                           : modelData.installed ? qsTr("Downloaded, %1").arg(modelData.size) : modelData.size)
            progress: loading ? modelData.percent / 100 : -1
            action: loading ? qsTr("Stop download") : modelData.installed ? qsTr("Delete from this computer") : qsTr("Download %1").arg(modelData.size)
            actionIcon: loading ? "close" : modelData.installed ? "delete" : "download"
            onClicked: Ui.set("speech_model", modelData.id)
            onActed: loading ? Core.send({ do: "cancel_model" }) : Core.send({ do: modelData.installed ? "delete_model" : "load_model", model: modelData.id })
        }
    }

    SettingTitle { visible: page.speech.languages.length > 0; text: qsTr("Language") }
    SettingRow {
        visible: page.speech.languages.length > 0
        iconName: "globe"
        title: qsTr("Spoken language")
        text: qsTr("The chosen model cannot detect it by itself")
        value: page.speech.languageName
        arrow: true
        onClicked: Ui.dialog("choose", { title: title, chosen: page.speech.language, choices: page.speech.languages, run: key => Ui.set("speech_language", key) })
    }

    SettingTitle { visible: page.speech.kept > 0; text: qsTr("Transcripts") }
    SettingRow {
        visible: page.speech.kept > 0
        iconName: "delete"
        danger: true
        title: qsTr("Delete all transcripts")
        text: page.speech.kept === 1 ? qsTr("1 on this computer, the voice message stays") : qsTr("%1 on this computer, the voice messages stay").arg(page.speech.kept)
        onClicked: Core.send({ do: "forget_transcripts" })
    }
}
