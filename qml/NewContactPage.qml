import QtQuick
import WhatsLight

// Adds somebody by number or username, or just writes to them
Item {
    id: page

    property bool byName: false
    property string error
    property bool waiting: false
    property bool saving: false
    property bool needsKey: false
    readonly property bool typed: byName ? username.text.trim().length > 2 && (!needsKey || key.text.length > 0) : phone.text.trim() !== ""

    function start(save) {
        if (!typed || waiting)
            return
        error = ""
        waiting = true
        saving = save
        if (byName)
            Core.send({ do: "find_username", name: username.text.trim().replace(/^@/, ""), key: key.text.trim() })
        else
            Core.send({ do: "new_contact", phone: phone.text, name: save ? name.text : "", to_phone: save && sync.checked })
    }

    Connections {
        target: Core
        function onHappened(event, data) {
            if (!page.waiting || event !== (page.byName ? "username_found" : "contact"))
                return
            page.waiting = false
            if (event === "username_found") {
                if (data.state === "none") {
                    page.error = page.needsKey ? qsTr("The username key is not right") : qsTr("Nobody uses this username")
                } else if (data.state === "key") {
                    page.needsKey = true
                    key.forceActiveFocus()
                } else {
                    if (page.saving)
                        Core.send({ do: "save_contact", id: data.id, name: name.text.trim(), phone: sync.checked })
                    Ui.pop()
                    Ui.openChat(data.id)
                }
            } else if (data.error) {
                page.error = data.error
            } else {
                Ui.pop()
                Ui.openChat(data.chat)
            }
        }
    }

    PageHeader { id: header; title: qsTr("New contact"); back: true; onBackClicked: Ui.pop() }

    Column {
        anchors { top: header.bottom; left: parent.left; right: parent.right; margins: 28; topMargin: 16 }
        spacing: 22
        Row {
            spacing: 8
            FilterChip { text: qsTr("Phone number"); chosen: !page.byName; onClicked: { page.byName = false; page.error = ""; phone.forceActiveFocus() } }
            FilterChip { text: qsTr("Username"); chosen: page.byName; onClicked: { page.byName = true; page.error = ""; username.forceActiveFocus() } }
        }
        LineField { id: name; width: parent.width; placeholderText: qsTr("Name"); Component.onCompleted: forceActiveFocus() }
        LineField {
            id: phone
            width: parent.width
            visible: !page.byName
            text: Ui.top && Ui.top.phone || ""
            placeholderText: qsTr("Phone number with country code")
            inputMethodHints: Qt.ImhDialableCharactersOnly
            wrong: page.error !== ""
            onTextEdited: page.error = ""
            onAccepted: page.start(name.text.trim() !== "")
        }
        LineField {
            id: username
            width: parent.width
            visible: page.byName
            placeholderText: qsTr("Username")
            wrong: page.error !== "" && !page.needsKey
            onTextEdited: { page.error = ""; page.needsKey = false; key.clear() }
            onAccepted: page.start(name.text.trim() !== "")
        }
        LineField {
            id: key
            width: parent.width
            visible: page.byName && page.needsKey
            placeholderText: qsTr("Username key")
            wrong: page.error !== ""
            onTextEdited: page.error = ""
            onAccepted: page.start(name.text.trim() !== "")
        }
        Label { width: parent.width; visible: page.byName && page.needsKey && !page.error; text: qsTr("This person only gets messages from people who know their username key"); wrapMode: Text.Wrap; size: 13; dim: true }
        Label { width: parent.width; visible: page.error; text: page.error; wrapMode: Text.Wrap; size: 13; color: Theme.negative }
        Item {
            width: parent.width
            height: Math.max(40, syncing.height)
            Column {
                id: syncing
                width: parent.width - 60
                anchors.verticalCenter: parent.verticalCenter
                Label { width: parent.width; text: qsTr("Sync contact to phone"); size: 15; wrapMode: Text.Wrap }
                Label { width: parent.width; wrapMode: Text.Wrap; text: qsTr("This contact is added to the address book of your phone"); size: 13; dim: true }
            }
            Toggle { id: sync; Accessible.name: qsTr("Sync contact to phone"); anchors { right: parent.right; verticalCenter: parent.verticalCenter } }
        }
        Flow {
            width: parent.width
            spacing: 10
            PushButton { text: qsTr("Save"); enabled: name.text.trim() && page.typed && !page.waiting; onClicked: page.start(true) }
            PushButton { outlined: true; text: qsTr("Chat without saving"); enabled: page.typed && !page.waiting; onClicked: page.start(false) }
        }
    }
}
