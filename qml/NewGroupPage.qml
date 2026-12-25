import QtQuick
import WhatsLight

// First the people, then name and picture
Item {
    id: page

    property bool naming: false
    property string picture
    property string error
    property bool waiting: false

    Connections {
        target: Core
        function onHappened(event, data) {
            if (event === "group_picture") {
                page.picture = data.path
            } else if (event === "group" && page.waiting) {
                page.waiting = false
                if (data.error) {
                    page.error = data.error
                } else {
                    Ui.stack = []
                    Ui.openChat(data.chat)
                }
            }
        }
    }

    PageHeader {
        id: header
        title: page.naming ? qsTr("New group") : qsTr("Add group members")
        back: true
        onBackClicked: page.naming ? page.naming = false : Ui.pop()
    }

    PeopleList {
        id: people
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 84 }
        visible: !page.naming
        choosing: true
        without: Core.state.me ? { [Core.state.me.id]: true } : ({})
    }
    IconButton {
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 }
        width: 48
        height: 48
        visible: !page.naming && people.chosenIds.length
        fill: Theme.accent
        tint: Theme.contentOnAccent
        iconName: "arrow-forward"
        hint: qsTr("Next")
        onClicked: { page.naming = true; name.forceActiveFocus() }
    }

    Column {
        anchors { top: header.bottom; left: parent.left; right: parent.right; margins: 28; topMargin: 20 }
        visible: page.naming
        spacing: 26
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 160
            height: 160
            radius: 80
            color: Theme.surfaceEmphasized
            Image {
                anchors.fill: parent
                source: Pictures.file(page.picture, -1)
                sourceSize: Qt.size(160 * Screen.devicePixelRatio, 160 * Screen.devicePixelRatio)
            }
            Column {
                anchors.centerIn: parent
                visible: !page.picture
                spacing: 6
                Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: "camera-filled"; size: 28 }
                Label { width: 120; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: qsTr("Add group icon"); size: 13; dim: true }
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "pick_group_picture" }) }
        }
        LineField { id: name; width: parent.width; maximumLength: 100; placeholderText: qsTr("Group subject"); onAccepted: create.clicked() }
        Label { width: parent.width; visible: page.error; text: page.error; wrapMode: Text.Wrap; size: 13; color: Theme.negative }
        Label { width: parent.width; text: qsTr("Members: %1").arg(people.chosenIds.length); size: 14; dim: true }
        IconButton {
            id: create
            anchors.horizontalCenter: parent.horizontalCenter
            width: 48
            height: 48
            enabled: name.text.trim() && !page.waiting
            fill: Theme.accent
            tint: Theme.contentOnAccent
            iconName: "check"
            hint: qsTr("Create group")
            onClicked: {
                if (!enabled)
                    return
                page.error = ""
                page.waiting = true
                Core.send({ do: "create_group", name: name.text, members: people.chosenIds, picture: page.picture || undefined })
            }
        }
    }
}
