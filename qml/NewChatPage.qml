import QtQuick
import WhatsLight

Item {
    PageHeader { id: header; title: qsTr("New chat"); back: true; onBackClicked: Ui.pop() }

    PeopleList {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        onPicked: person => { Ui.pop(); Ui.openChat(person.id) }
        header: [
            PersonRow { width: parent.width; iconName: "group-add"; title: qsTr("New group"); onClicked: Ui.push("newGroup") },
            PersonRow { width: parent.width; iconName: "person-add"; title: qsTr("New contact"); onClicked: Ui.push("newContact") },
            PersonRow { width: parent.width; iconName: "communities"; title: qsTr("New community"); onClicked: Ui.push("newCommunity") }
        ]
    }
}
