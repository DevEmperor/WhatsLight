import QtQuick
import WhatsLight

Dialog {
    id: dialog

    property var given: ({})
    property string time: "week"

    title: qsTr("Choose how long your pin lasts")
    text: qsTr("You can unpin at any time")
    confirm: qsTr("Pin")
    onConfirmed: Core.send({ do: "pin_for", chat: Ui.chat.id, id: given.message, time: time })
    Repeater {
        model: [{ text: qsTr("24 hours"), time: "day" }, { text: qsTr("7 days"), time: "week" }, { text: qsTr("30 days"), time: "month" }]
        Choice { required property var modelData; text: modelData.text; checked: dialog.time === modelData.time; onClicked: dialog.time = modelData.time }
    }
}
