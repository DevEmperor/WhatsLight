import QtQuick
import WhatsLight

// Who got, read and played a message
Item {
    id: drawer

    property var data_: ({})
    // Still to be seen for a moment when it closes
    readonly property var told: Ui.receipts || null
    onToldChanged: if (told) data_ = told

    component People: Column {
        id: people
        property string title
        property string iconName
        property color tint: Theme.contentDim
        property var list: []
        property int remaining: 0
        width: drawer.width
        visible: list.length > 0 || remaining > 0
        Row {
            x: 24
            height: 48
            spacing: 10
            Icon { anchors.verticalCenter: parent.verticalCenter; iconName: people.iconName; sourceSize: people.iconName.startsWith("tick") ? Qt.size(18, 12) : Qt.size(20, 20); color: people.tint }
            Label { anchors.verticalCenter: parent.verticalCenter; text: people.title; size: 14; strong: true; dim: true }
        }
        Repeater {
            model: people.list
            PersonRow { required property var modelData; width: people.width; person: modelData.id; title: modelData.name; text: modelData.time || "" }
        }
        Label { x: 24; bottomPadding: 14; visible: people.remaining > 0; text: qsTr("%1 remaining").arg(people.remaining); size: 14; dim: true }
    }

    DrawerHeader { id: header; title: qsTr("Message info"); onClosed: Ui.closeDrawer() }
    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20
        Column {
            id: column
            width: parent.width
            People { title: qsTr("Played by"); iconName: "mic-filled"; tint: Theme.read; list: drawer.data_.played || [] }
            People { title: qsTr("Read by"); iconName: "tick-double"; tint: Theme.read; list: drawer.data_.readBy || [] }
            People { title: qsTr("Delivered to"); iconName: "tick-double"; list: drawer.data_.deliveredTo || []; remaining: drawer.data_.remaining || 0 }
            Column {
                width: parent.width
                visible: !drawer.data_.group
                Repeater {
                    model: [
                        { title: qsTr("Read"), time: drawer.data_.read, tint: Theme.read },
                        { title: qsTr("Delivered"), time: drawer.data_.delivered, tint: Theme.contentDim }
                    ]
                    Item {
                        id: line
                        required property var modelData
                        width: column.width
                        height: 66
                        Icon { x: 24; y: 16; iconName: "tick-double"; sourceSize: Qt.size(18, 12); color: line.modelData.tint }
                        Label { x: 54; y: 10; text: line.modelData.title; size: 15.5 }
                        Label { x: 54; y: 33; text: line.modelData.time || "—"; size: 13.5; dim: true }
                    }
                }
            }
        }
    }
}
