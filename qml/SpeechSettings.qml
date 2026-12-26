import QtQuick
import WhatsLight

// Voice messages as text: the models, and the language of those that cannot hear it by themselves
Column {
    id: page

    readonly property var speech: Core.state.speech

    Label {
        x: 26
        width: parent.width - 52
        topPadding: 14
        text: qsTr("Move the pointer over a voice message and click the button beside it. The text is made on this computer and never sent anywhere.")
        size: 14
        dim: true
        wrapMode: Text.Wrap
        elide: Text.ElideNone
    }
    SettingTitle { text: qsTr("Speech model") }
    Repeater {
        model: page.speech.models
        Item {
            id: option
            required property var modelData
            readonly property bool loading: modelData.percent !== null
            width: parent.width
            height: words.height + 48
            SettingRow {
                id: words
                title: option.modelData.name
                text: option.modelData.text + "\n" + option.modelData.size + (option.modelData.installed ? ", " + qsTr("downloaded") : "")
                value: page.speech.model === option.modelData.id ? qsTr("Chosen") : ""
                onClicked: Ui.set("speech_model", option.modelData.id)
            }
            PushButton {
                x: 26
                y: words.height + 2
                height: 36
                outlined: true
                text: option.loading ? qsTr("Stop, %1 %").arg(option.modelData.percent) : option.modelData.installed ? qsTr("Delete") : qsTr("Download")
                onClicked: option.loading ? Core.send({ do: "cancel_model" })
                         : Core.send({ do: option.modelData.installed ? "delete_model" : "load_model", model: option.modelData.id })
            }
        }
    }
    SettingRow {
        visible: page.speech.languages.length > 0
        title: qsTr("Language of the voice messages")
        text: qsTr("The chosen model cannot detect it by itself")
        value: page.speech.languageName
        onClicked: Ui.dialog("choose", { title: title, chosen: page.speech.language, choices: page.speech.languages, run: key => Ui.set("speech_language", key) })
    }
    Item { width: 1; height: 10 }
    PushButton { x: 26; outlined: true; enabled: page.speech.kept > 0; text: qsTr("Delete all transcripts"); onClicked: Core.send({ do: "forget_transcripts" }) }
}
