import QtQuick
import WhatsLight

Dialog {
    property var given: ({})

    title: qsTr("Join \"%1\"?").arg(given.title || qsTr("Group"))
    text: qsTr("Everyone in the group will see your phone number.")
    confirm: qsTr("Join group")
    onConfirmed: Core.send({ do: "accept_invite", chat: given.chat, code: given.code, expires: given.expires || 0, admin: given.admin || "" })
}
