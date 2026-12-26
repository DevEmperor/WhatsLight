import QtQuick
import WhatsLight

// One community: what it is about, its groups, and for admins the ways to change them
Item {
    id: page

    property string community
    readonly property var data_: (Core.state.communities || []).find(one => one.id === community) || null
    readonly property var groups: data_ ? data_.groups : []
    readonly property var joined: groups.filter(group => group.row)
    readonly property var others: groups.filter(group => !group.row)
    readonly property bool admin: !!data_ && data_.admin

    component Group: PersonRow {
        required property var modelData
        width: page.width
        person: modelData.id
        group: true
        tinted: modelData.announcements
        symbol: tinted ? "announcement" : "group-filled"
        title: modelData.name
        text: modelData.members ? modelData.members === 1 ? qsTr("1 member") : qsTr("%1 members").arg(modelData.members) : ""
        note: modelData.row ? "" : qsTr("Join")
        onClicked: modelData.row ? Ui.openChat(modelData.id) : Ui.dialog("joinSubgroup", { community: page.community, group: modelData.id, title: modelData.name })
        onMenuWanted: (x, y, from) => page.groupMenu(modelData, x, y, from)
    }

    function groupMenu(group, x, y, from) {
        const given = { community: community, group: group.id, title: group.name }
        const entries = []
        if (group.row) {
            entries.push({ icon: "chats", text: qsTr("Open chat"), run: () => Ui.openChat(group.id) })
            entries.push({ icon: "info", text: qsTr("Group info"), run: () => Ui.showInfo(group.id) })
        } else {
            entries.push({ icon: "group-add", text: qsTr("Join group"), run: () => Ui.dialog("joinSubgroup", given) })
        }
        if (admin && !group.announcements)
            entries.push({ icon: "link-off", text: qsTr("Remove from community"), danger: true, run: () => Ui.dialog("unlinkGroup", Object.assign({ name: data_.name }, given)) })
        Ui.menu(entries, from, x, y)
    }

    // Deactivated, here or on the phone
    onData_Changed: if (!data_ && Ui.top && Ui.top.page === "community") Qt.callLater(Ui.pop)

    PageHeader {
        id: header
        title: qsTr("Community")
        back: true
        onBackClicked: Ui.pop()
        actions: IconButton {
            visible: page.admin
            iconName: "more"
            hint: qsTr("Menu")
            onClicked: Ui.menu([
                { icon: "group-add", text: qsTr("Create new group"), run: () => Ui.dialog("newSubgroup", { community: page.community, title: page.data_.name }) },
                { icon: "link", text: qsTr("Add existing groups"), run: () => Ui.dialog("addGroups", { community: page.community, title: page.data_.name }) },
                { separator: true },
                { icon: "delete", text: qsTr("Deactivate community"), danger: true, run: () => Ui.dialog("deactivateCommunity", { community: page.community, title: page.data_.name }) }
            ], this, width, height + 4)
        }
    }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20

        Column {
            id: column
            width: parent.width
            topPadding: 10
            Avatar { anchors.horizontalCenter: parent.horizontalCenter; size: 96; person: page.community; square: true }
            Label { anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(implicitWidth, parent.width - 40); topPadding: 14; text: page.data_ ? page.data_.name : ""; size: 20 }
            Label {
                anchors.horizontalCenter: parent.horizontalCenter
                topPadding: 2
                text: !page.data_ ? "" : page.data_.members ? qsTr("Community · %1 groups · %2 members").arg(page.groups.length).arg(page.data_.members) : qsTr("Community · %1 groups").arg(page.groups.length)
                size: 14
                dim: true
            }
            Item { width: 1; height: 16; visible: about.visible }
            LongText { id: about; x: 26; width: parent.width - 52; visible: text !== ""; text: page.data_ ? page.data_.text || "" : "" }
            Item { width: 1; height: 16 }
            Rectangle { width: parent.width; height: 10; color: Theme.gap }

            SettingTitle { line: false; text: qsTr("Groups you're in"); visible: page.joined.length > 0 }
            Repeater { model: page.joined; Group {} }
            SettingTitle { text: qsTr("Groups you can join"); visible: page.others.length > 0 }
            Repeater { model: page.others; Group {} }
            PersonRow {
                visible: page.admin
                width: column.width
                iconName: "add"
                title: qsTr("Add group")
                onClicked: Ui.menu([
                    { icon: "group-add", text: qsTr("Create new group"), run: () => Ui.dialog("newSubgroup", { community: page.community, title: page.data_.name }) },
                    { icon: "link", text: qsTr("Add existing groups"), run: () => Ui.dialog("addGroups", { community: page.community, title: page.data_.name }) }
                ], this, 80, 50)
            }
        }
    }
}
