import QtQuick
import WhatsLight

// Below the header of a chat with somebody who is not in the address book, or of a group such a person added us to
Rectangle {
    id: card

    readonly property var chat: Ui.chat
    readonly property var warning: chat ? chat.warning : null
    // Closed by the user, until the app starts again
    property var closed: ({})
    readonly property bool shown: !!warning && !chat.blocked && chat.closed === "" && !closed[chat.id]
    readonly property var groups: warning ? warning.groups || [] : []

    function hide() { closed = Object.assign({}, closed, { [chat.id]: true }) }

    height: shown ? words.height + 74 : 0
    visible: shown
    color: Theme.surface

    Rectangle { width: parent.width; height: 1; color: Theme.divider }
    Avatar { x: 24; y: 14; size: 40; person: card.chat ? card.chat.id : ""; group: !!card.chat && card.chat.group }
    Column {
        id: words
        x: 78
        y: 12
        width: parent.width - x - 60
        spacing: 2
        Label {
            width: parent.width
            text: !card.shown ? "" : card.chat.group ? qsTr("%1 added you to this group").arg(card.warning.name)
                  : [card.warning.name, card.warning.phone].filter(part => part).join(" · ")
            size: 15
            strong: true
        }
        Paragraph {
            width: parent.width
            elide: Text.ElideRight
            maximumLineCount: 2
            size: 13.5
            dim: true
            text: !card.shown ? "" : card.chat.group ? qsTr("%1 is not in your contacts").arg(card.warning.phone || card.warning.name)
                  : card.groups.length ? qsTr("Not in your contacts. Groups in common: %1").arg(card.groups.join(", "))
                  : qsTr("Not in your contacts. No groups in common")
        }
    }
    Row {
        anchors { left: words.left; leftMargin: -12; top: words.bottom; topMargin: 6 }
        spacing: 2
        Repeater {
            model: !card.shown ? [] : card.chat.group ? [
                { text: qsTr("Exit group"), danger: true, run: () => Ui.dialog("leave", { chat: card.chat.id, title: card.chat.title }) },
                { text: qsTr("Report"), danger: true, run: () => Ui.dialog("report", { chat: card.chat.id, title: card.chat.title, group: true }) },
                { text: qsTr("Keep"), danger: false, run: () => card.hide() }
            ] : [
                { text: qsTr("Block"), danger: true, run: () => Ui.dialog("block", { chat: card.chat.id, title: card.chat.title }) },
                { text: qsTr("Report"), danger: true, run: () => Ui.dialog("report", { chat: card.chat.id, title: card.chat.title }) },
                { text: qsTr("Add contact"), danger: false, run: () => Ui.dialog("saveContact", { id: card.chat.id, name: card.chat.title.replace(/^~/, ""), phone: "" }) }
            ]
            PushButton { required property var modelData; flat: true; danger: modelData.danger; text: modelData.text; onClicked: modelData.run() }
        }
    }
    IconButton {
        anchors { right: parent.right; rightMargin: 12; top: parent.top; topMargin: 10 }
        width: 34
        height: 34
        iconName: "close"
        iconSize: 18
        tint: Theme.contentDim
        hint: qsTr("Close")
        onClicked: card.hide()
    }
}
