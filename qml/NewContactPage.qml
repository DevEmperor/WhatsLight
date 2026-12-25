import QtQuick
import WhatsLight

// Adds somebody by number, or just writes to them
Item {
    id: page

    property string error
    property bool waiting: false
    property bool saving: false

    function start(save) {
        error = ""
        waiting = true
        saving = save
        Core.send({ do: "new_contact", phone: phone.text, name: save ? name.text : "", to_phone: save && sync.checked })
    }

    Connections {
        target: Core
        function onHappened(event, data) {
            if (event !== "contact" || !page.waiting)
                return
            page.waiting = false
            if (data.error) {
                page.error = data.error
            } else {
                Ui.pop()
                Ui.openChat(data.chat)
            }
        }
    }

    PageHeader { id: header; title: qsTr("New contact"); back: true; onBackClicked: Ui.pop() }

    Column {
        anchors { top: header.bottom; left: parent.left; right: parent.right; margins: 28; topMargin: 24 }
        spacing: 22
        LineField { id: name; width: parent.width; placeholderText: qsTr("Name"); Component.onCompleted: forceActiveFocus() }
        LineField {
            id: phone
            width: parent.width
            placeholderText: qsTr("Phone number with country code")
            inputMethodHints: Qt.ImhDialableCharactersOnly
            wrong: page.error !== ""
            onTextEdited: page.error = ""
            onAccepted: page.start(name.text.trim() !== "")
        }
        Label { width: parent.width; visible: page.error; text: page.error; wrapMode: Text.Wrap; size: 13; color: Theme.negative }
        Item {
            width: parent.width
            height: 40
            Column {
                width: parent.width - 60
                anchors.verticalCenter: parent.verticalCenter
                Label { text: qsTr("Sync contact to phone"); size: 15 }
                Label { width: parent.width; wrapMode: Text.Wrap; text: qsTr("This contact is added to the address book of your phone"); size: 13; dim: true }
            }
            Toggle { id: sync; anchors { right: parent.right; verticalCenter: parent.verticalCenter } }
        }
        Row {
            spacing: 10
            PushButton { text: qsTr("Save"); enabled: name.text.trim() && phone.text.trim() && !page.waiting; onClicked: page.start(true) }
            PushButton { outlined: true; text: qsTr("Chat without saving"); enabled: phone.text.trim() && !page.waiting; onClicked: page.start(false) }
        }
    }
}
