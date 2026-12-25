import QtQuick
import WhatsLight

// Name, description and first groups of a new community
Item {
    id: page

    PageHeader { id: header; title: qsTr("New community"); back: true; onBackClicked: Ui.pop() }

    Column {
        id: fields
        anchors { top: header.bottom; left: parent.left; right: parent.right; margins: 28; topMargin: 8 }
        spacing: 16
        Label { width: parent.width; text: qsTr("A community brings groups together under one name. Its announcements reach everybody in it."); size: 14; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        LineField { id: name; width: parent.width; maximumLength: 100; placeholderText: qsTr("Community name") }
        LineField { id: words; width: parent.width; maximumLength: 2048; placeholderText: qsTr("Community description (optional)") }
        Label { text: qsTr("Groups to add"); size: 14.5; strong: true; color: Theme.link }
    }
    GroupChooser {
        id: groups
        anchors { top: fields.bottom; topMargin: 6; left: parent.left; right: parent.right; bottom: create.top; bottomMargin: 12 }
    }
    IconButton {
        id: create
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 }
        width: 48
        height: 48
        enabled: name.text.trim() !== ""
        fill: Theme.accent
        tint: Theme.contentOnAccent
        iconName: "check"
        hint: qsTr("Create community")
        onClicked: {
            Core.send({ do: "create_community", name: name.text.trim(), text: words.text.trim(), groups: groups.chosenIds })
            Ui.go("communities")
        }
    }
    Component.onCompleted: name.forceActiveFocus()
}
