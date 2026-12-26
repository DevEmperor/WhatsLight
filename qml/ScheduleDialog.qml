import QtQuick
import WhatsLight

// Sends a text later. WhatsApp keeps it and sends it, also while this computer is off.
Dialog {
    id: dialog

    property var given: ({}) // {chat, text, done}
    readonly property int latest: Math.floor(Date.now() / 1000) + 14 * 86400

    title: qsTr("Schedule message")
    text: qsTr("WhatsApp sends it at the chosen time, up to 14 days ahead. You can cancel it until then.")
    confirm: qsTr("Schedule")
    ready: moment.valid && moment.seconds < latest
    onAboutToShow: moment.set(Math.ceil(Date.now() / 3600000 + 1) * 3600)
    onConfirmed: {
        Core.send({ do: "schedule", chat: given.chat, text: given.text, at: moment.seconds })
        given.done()
    }
    Label { width: parent.width; text: dialog.given.text || ""; size: 14.5; wrapMode: Text.Wrap; maximumLineCount: 4; bottomPadding: 10 }
    MomentField { id: moment }
}
