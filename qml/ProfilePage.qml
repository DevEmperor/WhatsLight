import QtQuick
import WhatsLight

Item {
    id: page

    readonly property var me: Core.state.me || ({})

    PageHeader { id: header; title: qsTr("Profile") }

    Column {
        anchors { top: header.bottom; topMargin: 16; left: parent.left; right: parent.right }
        spacing: 4

        Item {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 156
            height: 176
            Avatar { size: 156; person: page.me.id || "" }
            Rectangle {
                width: 156
                height: 156
                radius: 78
                color: Qt.rgba(0, 0, 0, 0.45)
                visible: hover.hovered
                Column {
                    anchors.centerIn: parent
                    spacing: 6
                    Icon { anchors.horizontalCenter: parent.horizontalCenter; iconName: "camera-filled"; color: "white" }
                    Label { text: qsTr("Change"); size: 13; color: "white" }
                }
            }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "profile_picture" }) }
        }
        EditableLine { iconName: "person"; title: qsTr("Name"); text: page.me.name || ""; most: 25; onSaved: text => Core.send({ do: "profile", name: text }) }
        EditableLine { iconName: "info"; title: qsTr("About"); text: page.me.about || ""; most: 139; onSaved: text => Core.send({ do: "profile", about: text }) }
        SettingRow {
            iconName: "phone"
            title: qsTr("Phone")
            text: page.me.phone || ""
            onClicked: { Desktop.copy(page.me.phone); Ui.toast(qsTr("Phone number copied")) }
        }
    }
}
