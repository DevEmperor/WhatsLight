import QtQuick
import WhatsLight

// A group of a community that we are in, with its last message
ChatRow {
    property var group

    row: Object.assign({}, group.row, { title: group.name, announcements: group.announcements })
    onClicked: Ui.openChat(group.id)
}
