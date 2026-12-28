import QtQuick
import WhatsLight

Item {
    id: page

    readonly property var me: Core.state.me || ({})
    readonly property var username: Ui.more.username || ({})
    // It is kept for us, but nobody can use it yet
    readonly property bool reserved: username.state === "RESERVED"

    function usernameEntries() {
        const copy = { icon: "copy", text: qsTr("Copy username"), run: () => { Desktop.copy(username.name); Ui.toast(qsTr("Username copied")) } }
        if (reserved)
            return [copy]
        return [copy,
                { icon: "edit", text: qsTr("Change username"), run: () => Ui.dialog("username", { name: username.name }) },
                { icon: "key", text: qsTr("Username key"), run: () => Ui.dialog("usernameKey", { key: username.key || "" }) },
                { separator: true },
                { icon: "delete", text: qsTr("Delete username"), danger: true, run: () => Ui.dialog("deleteUsername") }]
    }

    PageHeader { id: header; title: qsTr("Profile") }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 36

        Column {
            id: column
            y: 16
            width: parent.width
            spacing: 4

            Item {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 156
                height: 176
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Change your picture")
                Accessible.onPressAction: Core.send({ do: "profile_picture" })
                Keys.onReturnPressed: Core.send({ do: "profile_picture" })
                Keys.onSpacePressed: Core.send({ do: "profile_picture" })
                Avatar { size: 156; person: page.me.id || "" }
                Rectangle {
                    width: 156
                    height: 156
                    radius: 78
                    color: Qt.rgba(0, 0, 0, 0.45)
                    visible: hover.hovered || parent.activeFocus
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
            SettingRow { iconName: "info"; entry: true; empty: !page.me.about; title: qsTr("About"); text: page.me.about || qsTr("Not set, click to write something"); onClicked: Ui.dialog("aboutMe", { text: page.me.about || "" }) }
            SettingRow {
                iconName: "phone"
                entry: true
                title: qsTr("Phone")
                text: page.me.phone || ""
                onClicked: { Desktop.copy(page.me.phone); Ui.toast(qsTr("Phone number copied")) }
            }
            SettingRow {
                id: handle
                iconName: "at"
                entry: !!page.username.name
                title: page.reserved ? qsTr("Reserved username") : page.username.name ? qsTr("Username") : qsTr("Create username")
                text: page.username.key ? qsTr("%1, with the key %2").arg(page.username.name).arg(page.username.key)
                                        : page.username.name || qsTr("So people can write to you without your number")
                onClicked: page.username.name ? Ui.menu(page.usernameEntries(), handle, 60, height - 8) : Ui.dialog("username")
            }
            SettingRow { iconName: "qr"; title: qsTr("Your QR code"); text: qsTr("For people who want to write to you"); onClicked: Ui.dialog("myCode") }
            Paragraph {
                x: 26
                width: parent.width - 52
                topPadding: 14
                text: qsTr("Two-step verification and the list of linked devices can only be changed on your phone")
                size: 13.5
                dim: true
            }

            SettingTitle { text: qsTr("Accounts") }
            Repeater {
                model: Ui.accounts.length > 1 ? Ui.accounts : []
                PersonRow {
                    id: account
                    required property var modelData
                    readonly property string unread: modelData.messages === 1 ? qsTr("1 unread message") : modelData.messages ? qsTr("%1 unread messages").arg(modelData.messages) : ""
                    width: column.width
                    title: Ui.accountName(modelData)
                    text: !modelData.linked ? qsTr("Not linked") : [modelData.muted ? qsTr("Muted") : "", unread || modelData.phone || ""].filter(part => part).join(" · ")
                    note: modelData.shown ? qsTr("Shown") : ""
                    file: modelData.picture || ""
                    version: modelData.version || 0
                    onClicked: modelData.shown ? open(width / 2, height / 2) : Ui.showAccount(modelData.id)
                    onMenuWanted: (x, y) => open(x, y)
                    function open(x, y) { Ui.menu(Ui.accountEntries(modelData), account, x, y) }
                }
            }
            SettingRow { iconName: "person-add"; title: qsTr("Add account"); text: qsTr("Another number, linked beside this one"); onClicked: Core.send({ do: "add_account" }) }
        }
    }
}
