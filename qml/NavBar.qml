import QtQuick
import WhatsLight

// The narrow bar on the far left
Rectangle {
    id: bar

    readonly property var counts: Core.state.counts

    width: Theme.navWidth
    color: Theme.navBar

    component Count: Badge {
        property int count: 0
        property bool muted: false
        visible: count > 0
        size: 18
        textSize: 11
        color: muted ? Theme.contentDimSolid : Theme.accent
        ink: muted ? Theme.surface : Theme.contentOnAccent
        text: count > 99 ? "99+" : count
    }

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
            visible: opacity > 0
            opacity: entry.active || hover.hovered || entry.activeFocus ? 1 : 0
            scale: 0.8 + 0.2 * opacity
            Behavior on opacity { NumberAnimation { duration: Theme.time(110) } }
        }
        Icon {
            anchors.centerIn: parent
            iconName: entry.active && entry.filled ? entry.iconName + "-filled" : entry.iconName
            color: entry.active ? Theme.content : Theme.contentDim
        }
        Count { x: 34; y: 5; count: entry.count }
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
    // A picture instead of an icon
    component Face: Item {
        id: face

        property string text
        property int count: 0
        property bool muted: false
        property alias picture: picture
        signal clicked()
        signal menuWanted()

        width: Theme.navWidth
        height: 48
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: count ? qsTr("%1, %2 unread").arg(text).arg(count) : text
        Accessible.onPressAction: clicked()
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Keys.onMenuPressed: menuWanted()

        Rectangle { anchors.centerIn: parent; width: 40; height: 40; radius: 20; color: Theme.surfaceHighlight; visible: face.activeFocus }
        Avatar { id: picture; anchors.centerIn: parent; size: 32 }
        Count { x: 36; y: 4; count: face.count; muted: face.muted }
        HoverHandler { id: over; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: face.clicked() }
        TapHandler { acceptedButtons: Qt.RightButton; onTapped: face.menuWanted() }
        Hint { text: face.text; shown: over.hovered; x: parent.width - 4; y: (parent.height - height) / 2 }
    }

    Column {
        id: bottom
        anchors { bottom: parent.bottom; bottomMargin: 10 }
        // The other accounts, as many as there is room for. All of them are on the profile page.
        Repeater {
            model: Ui.otherAccounts.slice(0, Math.max(0, Math.floor((bar.height - 10 - 5 * 48 - 3 * 48 - 26) / 48)))
            Face {
                id: other
                required property var modelData
                text: Ui.accountName(modelData)
                count: modelData.messages
                muted: modelData.muted
                picture.file: modelData.picture || ""
                picture.version: modelData.version || 0
                onClicked: Ui.showAccount(modelData.id)
                onMenuWanted: Ui.menu(Ui.accountEntries(modelData), other, other.width - 8, other.height / 2)
            }
        }
        Item {
            width: Theme.navWidth
            height: 13
            visible: Ui.otherAccounts.length > 0
            Divider { anchors.centerIn: parent; width: 32 }
        }
        Entry { name: "media"; iconName: "image"; filled: false; text: qsTr("Media"); onClicked: Ui.go("media") }
        Entry { name: "settings"; iconName: "settings"; text: qsTr("Settings"); onClicked: Ui.go("settings") }
        Face { text: qsTr("Profile"); picture.person: Core.state.me ? Core.state.me.id || "" : ""; onClicked: Ui.go("profile"); onMenuWanted: Ui.go("profile") }
    }
}
