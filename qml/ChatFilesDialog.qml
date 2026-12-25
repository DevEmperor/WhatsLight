import QtQuick
import WhatsLight

// Files of one chat on this computer by kind, to delete some of them
Dialog {
    id: dialog

    property var given: ({}) // {chat, title}
    readonly property var files: Core.state.files || null
    readonly property var row: files ? files.chats.find(chat => chat.id === given.chat) || null : null
    readonly property var names: ({ photos: qsTr("Photos"), videos: qsTr("Videos"), audio: qsTr("Audio"), documents: qsTr("Documents"), other: qsTr("Stickers and others") })
    property var chosen: ({})
    readonly property var kinds: Object.keys(chosen).filter(kind => chosen[kind])

    title: qsTr("Files from %1").arg(given.title)
    text: !files ? qsTr("Loading") : !row ? qsTr("No files of this chat are on this computer.")
          : qsTr("They are loaded again when you open them, as long as your phone still has them. Messages stay.")
    confirm: row ? qsTr("Delete") : ""
    cancel: row ? qsTr("Cancel") : qsTr("Close")
    danger: true
    ready: kinds.length > 0
    onOpened: Core.send({ do: "load_storage" })
    onConfirmed: Core.send({ do: "delete_chat_files", chat: given.chat, kinds: kinds })

    Repeater {
        model: dialog.row ? dialog.row.kinds : []
        Choice {
            required property var modelData
            box: true
            text: dialog.names[modelData.kind] + ", " + modelData.size
            checked: !!dialog.chosen[modelData.kind]
            onClicked: { const next = Object.assign({}, dialog.chosen); next[modelData.kind] = !checked; dialog.chosen = next }
        }
    }
}
