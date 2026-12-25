import QtQuick
import WhatsLight

// Writes a chat to a text file, or to an archive together with its files
Dialog {
    id: dialog

    property var given: ({}) // {chat, title}
    property bool media: false

    title: qsTr("Export chat")
    text: qsTr("Saves the messages of \"%1\" that are on this computer. The file is not encrypted, so keep it in a safe place.").arg(given.title || "")
    confirm: qsTr("Export")
    onConfirmed: Core.send({ do: "export", chat: given.chat, media: media })

    Choice { text: qsTr("Messages only, as a text file"); checked: !dialog.media; onClicked: dialog.media = false }
    Choice { text: qsTr("With photos, videos and files, as a ZIP archive"); checked: dialog.media; onClicked: dialog.media = true }
}
