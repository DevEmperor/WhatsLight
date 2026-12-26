import QtQuick
import WhatsLight

// Shared contacts, each with a way to write to them
Bubble {
    id: row

    readonly property var people: message.extra.people || []
    readonly property var first: people[0] || ({ name: "", phone: "", id: "" })

    paddingTop: 6
    paddingBottom: 0
    paddingLeft: 0
    paddingRight: 0
    metaBottom: 45
    contentWidth: Math.min(maximumContentWidth, 300)
    contentHeight: 110

    Avatar { x: 10; y: 6; size: 46; person: row.first.id }
    Column {
        x: 68
        y: 8
        width: parent.width - x - 12
        Label {
            width: parent.width
            text: row.people.length > 1 ? qsTr("%1 and %2 more").arg(row.first.name).arg(row.people.length - 1) : row.first.name
            size: 15.5
        }
        Label { width: parent.width; text: row.first.phone; size: 13; dim: true }
    }
    Rectangle { y: 70; width: parent.width; height: 1; color: Theme.divider }
    Row {
        y: 71
        width: parent.width
        height: 39
        Repeater {
            id: actions
            model: row.people.length > 1 ? [qsTr("View all")] : row.first.id ? [qsTr("Message"), qsTr("Save contact")] : [qsTr("Copy number")]
            Item {
                id: action
                required property string modelData
                required property int index
                width: row.contentWidth / actions.count
                height: 39
                Accessible.role: Accessible.Button
                Accessible.name: modelData
                Rectangle { visible: action.index > 0; width: 1; height: parent.height; color: Theme.divider }
                Label { anchors.centerIn: parent; text: action.modelData; size: 14; strong: true; color: Theme.chatLink }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler {
                    onTapped: {
                        if (row.people.length > 1)
                            Ui.dialog("contacts", { people: row.people })
                        else if (!row.first.id)
                            Desktop.copy(row.first.phone)
                        else if (action.index === 0)
                            Ui.openChat(row.first.id)
                        else
                            Ui.dialog("saveContact", { id: row.first.id, name: row.first.name, phone: row.first.phone })
                    }
                }
            }
        }
    }
}
