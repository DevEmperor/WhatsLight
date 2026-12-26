import QtQuick
import WhatsLight

Item {
    id: page

    readonly property var me: Core.state.me || ({})
    readonly property var username: Ui.more.username || ({})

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
        SettingRow { iconName: "info"; title: qsTr("About"); text: page.me.about || qsTr("Nothing yet"); onClicked: Ui.dialog("aboutMe", { text: page.me.about || "" }) }
        SettingRow {
            iconName: "phone"
            title: qsTr("Phone")
            text: page.me.phone || ""
            onClicked: { Desktop.copy(page.me.phone); Ui.toast(qsTr("Phone number copied")) }
        }
        SettingRow {
            visible: !!page.username.name
            iconName: "at"
            title: qsTr("Username")
            text: page.username.key ? qsTr("%1, with the key %2").arg(page.username.name).arg(page.username.key) : page.username.name || ""
            onClicked: { Desktop.copy(page.username.name); Ui.toast(qsTr("Username copied")) }
        }
        SettingRow { iconName: "qr"; title: qsTr("Your QR code"); text: qsTr("For people who want to write to you"); onClicked: Ui.dialog("myCode") }
        Label {
            x: 26
            width: parent.width - 52
            topPadding: 14
            text: qsTr("The username, two-step verification and the list of linked devices can only be changed on your phone.")
            size: 13.5
            dim: true
            wrapMode: Text.Wrap
            elide: Text.ElideNone
        }
    }
}
