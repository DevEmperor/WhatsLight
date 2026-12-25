import QtQuick
import WhatsLight

// The narrow bar on the far left
Rectangle {
    id: bar

    readonly property var counts: Core.state.counts

    width: Theme.navWidth
    color: Theme.navBar

    component Entry: Item {
        id: entry

        property string name
        property string iconName
        property string text
        property int count: 0
        property bool dot: false
        property bool filled: true
        property bool active: Ui.page === name && !Ui.stack.length
        signal clicked()

        width: Theme.navWidth
        height: 48
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: text
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()

        Rectangle {
            anchors.centerIn: parent
            width: 40
            height: 40
            radius: 20
            color: entry.active ? Theme.surfaceSelected : Theme.surfaceHighlight
            visible: entry.active || hover.hovered || entry.activeFocus
        }
        Icon {
            anchors.centerIn: parent
            iconName: entry.active && entry.filled ? entry.iconName + "-filled" : entry.iconName
            color: entry.active ? Theme.content : Theme.contentDim
        }
        Rectangle {
            x: 34
            y: 5
            visible: entry.count > 0
            width: Math.max(18, number.implicitWidth + 10)
            height: 18
            radius: 9
            color: Theme.accent
            border { width: 0 }
            Label {
                id: number
                anchors.centerIn: parent
                text: entry.count > 99 ? "99+" : entry.count
                size: 11
                strong: true
                color: Theme.contentOnAccent
            }
        }
        Rectangle {
            x: 40
            y: 9
            width: 8
            height: 8
            radius: 4
            color: Theme.accent
            visible: entry.dot && !entry.count
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: entry.clicked() }
        Hint { text: entry.text; shown: hover.hovered; x: parent.width - 4; y: (parent.height - height) / 2 }
    }

    Column {
        y: 10
        Entry { name: "chats"; iconName: "chats"; text: qsTr("Chats"); count: bar.counts ? bar.counts.chats : 0; onClicked: Ui.go("chats") }
        Entry { name: "calls"; iconName: "call"; text: qsTr("Calls"); count: bar.counts ? bar.counts.missedCalls : 0; onClicked: Ui.go("calls") }
        Entry { name: "status"; iconName: "status"; text: qsTr("Status"); dot: bar.counts ? bar.counts.status > 0 : false; onClicked: Ui.go("status") }
        Entry { name: "channels"; iconName: "channels"; text: qsTr("Channels"); onClicked: Ui.go("channels") }
        Entry { name: "communities"; iconName: "communities"; text: qsTr("Communities"); onClicked: Ui.go("communities") }
    }
    Column {
        anchors { bottom: parent.bottom; bottomMargin: 10 }
        Entry { name: "media"; iconName: "image"; filled: false; text: qsTr("Media"); onClicked: Ui.go("media") }
        Entry { name: "settings"; iconName: "settings"; text: qsTr("Settings"); onClicked: Ui.go("settings") }
        Item {
            width: Theme.navWidth
            height: 48
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Profile")
            Avatar { anchors.centerIn: parent; size: 32; person: Core.state.me ? Core.state.me.id || "" : "" }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Ui.go("profile") }
            Hint { text: qsTr("Profile"); shown: hover.hovered; x: parent.width - 4; y: (parent.height - height) / 2 }
        }
    }
}
