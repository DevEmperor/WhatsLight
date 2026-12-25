import QtQuick
import WhatsLight

// Reports a chat or some of its messages to WhatsApp
Dialog {
    id: dialog

    property var given: ({}) // {chat, title, group, messages}
    property bool also: !given.messages

    title: given.messages ? (given.messages.length > 1 ? qsTr("Report these messages to WhatsApp?") : qsTr("Report this message to WhatsApp?")) : qsTr("Report %1 to WhatsApp?").arg(given.title)
    text: given.messages ? qsTr("The chosen messages are forwarded to WhatsApp. The sender won't be notified.")
                         : qsTr("The last 5 messages of this chat are forwarded to WhatsApp. No one in this chat will be notified.")
    confirm: qsTr("Report")
    danger: true
    onConfirmed: {
        Core.send({ do: "report", chat: given.chat, messages: given.messages || [] })
        if (also && !given.messages)
            Core.send(given.group ? { do: "leave_chat", chat: given.chat } : { do: "block", chat: given.chat, on: true })
        Ui.stopSelecting()
    }
    Choice {
        visible: !dialog.given.messages
        box: true
        text: dialog.given.group ? qsTr("Exit the group") : qsTr("Block %1").arg(dialog.given.title || "")
        checked: dialog.also
        onClicked: dialog.also = !dialog.also
    }
}
