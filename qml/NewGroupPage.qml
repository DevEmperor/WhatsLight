import QtQuick
import WhatsLight

// First the people, then name, picture and rights
Item {
    id: page

    property bool naming: false
    property bool open: false // the permissions
    property string picture
    property string error
    property bool waiting: false
    property int seconds: Ui.more.timer || 0
    // What members may do, as WhatsApp sets it for a new group
    readonly property var usual: ({ info: true, send: true, add: true, link: false, history: false, approve: false })
    property var rights: usual

    function choosePicture(from) {
        Ui.menu([
            { icon: "image", text: qsTr("Choose a photo"), run: () => Core.send({ do: "pick_group_picture" }) },
            { icon: "emoji", text: qsTr("Use an emoji"), run: () => Ui.dialog("emojiPicture", { run: path => page.picture = path }) },
            page.picture ? { icon: "delete", text: qsTr("Remove photo"), danger: true, run: () => page.picture = "" } : null
        ].filter(entry => entry), from, from.width / 2 - 100, from.height - 20)
    }
    function allow(name) { rights = Object.assign({}, rights, { [name]: !rights[name] }) }
    // The group has to exist before it can be set up
    function setUp(chat) {
        if (seconds !== (Ui.more.timer || 0))
            Core.send({ do: "disappearing", chat: chat, seconds: seconds })
        for (const name of ["info", "send", "add", "approve"])
            if (rights[name] !== usual[name])
                Core.send({ do: "group_permission", chat: chat, permission: name, members: rights[name] })
        for (const name of ["link", "history"])
            if (rights[name] !== usual[name])
                Core.send({ do: "member_right", chat: chat, right: name, members: rights[name] })
    }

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
                    page.setUp(data.chat)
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
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: chosenIds.length ? 84 : 0 }
        visible: !page.naming
        choosing: true
        without: Core.state.me ? { [Core.state.me.id]: true } : ({})
    }
    PageButton {
        visible: !page.naming && people.chosenIds.length
        iconName: "arrow-forward"
        hint: qsTr("Next")
        onClicked: { page.naming = true; name.forceActiveFocus() }
    }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: create.top; bottomMargin: 12 }
        visible: page.naming
        contentHeight: form.height + 30

        Column {
            id: form
            y: 20
            width: parent.width
            spacing: 22

            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 160
                height: 160
                radius: 80
                activeFocusOnTab: true
                Accessible.role: Accessible.Button
                Accessible.name: page.picture ? qsTr("Change group icon") : qsTr("Add group icon")
                Accessible.onPressAction: page.choosePicture(this)
                Keys.onReturnPressed: page.choosePicture(this)
                Keys.onSpacePressed: page.choosePicture(this)
                border { width: activeFocus ? 2 : 0; color: Theme.accent }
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
                TapHandler { onTapped: page.choosePicture(parent) }
            }
            LineField { id: name; x: 28; width: parent.width - 56; maximumLength: 100; placeholderText: qsTr("Group subject"); onAccepted: create.clicked() }
            Label { x: 28; width: parent.width - 56; visible: page.error; text: page.error; wrapMode: Text.Wrap; size: 13; color: Theme.negative }
            Label { x: 28; width: parent.width - 56; text: qsTr("Members: %1").arg(people.chosenIds.length); size: 14; dim: true }
            Column {
                width: parent.width
                SettingRow {
                    id: timer
                    iconName: "timer"
                    title: qsTr("Disappearing messages")
                    value: page.seconds === 0 ? qsTr("Off") : page.seconds === 86400 ? qsTr("24 hours") : page.seconds === 604800 ? qsTr("7 days") : qsTr("90 days")
                    arrow: true
                    onClicked: Ui.menu([[qsTr("24 hours"), 86400], [qsTr("7 days"), 604800], [qsTr("90 days"), 7776000], [qsTr("Off"), 0]].map(entry => ({
                        text: entry[0], run: () => { page.seconds = entry[1] }
                    })), timer, timer.width - 220, 46)
                }
                SettingRow { iconName: "settings"; title: qsTr("Group permissions"); arrow: !page.open; onClicked: page.open = !page.open }
                Column {
                    width: parent.width
                    visible: page.open
                    SettingRow { title: qsTr("Members can edit group settings"); toggles: true; on: page.rights.info; onClicked: page.allow("info") }
                    SettingRow { title: qsTr("Members can send messages"); toggles: true; on: page.rights.send; onClicked: page.allow("send") }
                    SettingRow { title: qsTr("Members can add others"); toggles: true; on: page.rights.add; onClicked: page.allow("add") }
                    SettingRow { title: qsTr("Members can invite via link"); toggles: true; on: page.rights.link; onClicked: page.allow("link") }
                    SettingRow { title: qsTr("Members can send message history to new members"); toggles: true; on: page.rights.history; onClicked: page.allow("history") }
                    SettingRow { title: qsTr("Admins approve new members"); toggles: true; on: page.rights.approve; onClicked: page.allow("approve") }
                }
            }
        }
    }
    PageButton {
        id: create
        visible: page.naming
        enabled: name.text.trim() && !page.waiting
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
