import QtQuick
import WhatsLight

// A moment of one's own for a reminder
Dialog {
    id: dialog

    property var given: ({}) // {id, chat, at}

    title: qsTr("Remind me")
    text: given.id ? qsTr("A notification brings the message back at this time. If WhatsLight is not running then, it comes with the next start.")
                   : qsTr("A notification brings you back to this chat at this time. If WhatsLight is not running then, it comes with the next start.")
    confirm: qsTr("Remind me")
    ready: moment.valid
    onAboutToShow: moment.set(given.at * 1000 > Date.now() ? given.at : Math.ceil(Date.now() / 3600000 + 1) * 3600)
    onConfirmed: Ui.remind(given.id, given.chat, moment.seconds)
    MomentField { id: moment }
}
