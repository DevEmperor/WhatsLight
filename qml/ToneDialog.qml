import QtQuick
import QtQuick.Dialogs
import WhatsLight

// Chooses a sound. Each one is played as soon as it is clicked.
Dialog {
    id: dialog

    // {title, chosen, follows: true if the chat can follow the others, run(tone)}
    property var given: ({})
    property string chosen: given.chosen || ""
    readonly property bool own: chosen.startsWith("/")

    function choose(tone) {
        chosen = tone
        if (tone)
            Desktop.play(tone)
    }

    title: given.title || ""
    confirm: qsTr("Save")
    onConfirmed: given.run(chosen)

    Repeater {
        model: (dialog.given.follows ? [{ key: "", label: qsTr("The same as for all chats") }] : []).concat(Tones.all)
        Choice {
            required property var modelData
            text: modelData.label
            checked: dialog.chosen === modelData.key
            onClicked: dialog.choose(modelData.key)
        }
    }
    Choice {
        text: dialog.own ? Tones.name(dialog.chosen) : qsTr("File from this computer")
        checked: dialog.own
        onClicked: sound.open()
    }

    FileDialog {
        id: sound
        parentWindow: Ui.window
        nameFilters: [qsTr("Sounds (*.ogg *.oga *.opus *.mp3 *.wav *.flac *.m4a)")]
        onAccepted: dialog.choose(Desktop.localFiles([selectedFile])[0])
    }
}
