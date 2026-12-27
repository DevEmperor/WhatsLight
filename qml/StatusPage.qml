import QtQuick
import QtQuick.Dialogs
import WhatsLight

Item {
    id: page

    readonly property var people: Core.state.statuses || []
    readonly property var mine: people.find(person => person.me) || null
    readonly property var fresh: people.filter(person => !person.me && !person.muted && person.seen < person.items.length)
    readonly property var viewed: people.filter(person => !person.me && !person.muted && person.seen >= person.items.length)
    readonly property var muted: people.filter(person => !person.me && person.muted)
    property bool mutedOpen: false

    function personMenu(person, item, x, y) {
        Ui.menu([
            { icon: "chats", text: qsTr("Message %1").arg(person.name.replace(/^~/, "")), run: () => Ui.openChat(person.id) },
            { icon: "info", text: qsTr("Contact info"), run: () => Ui.showInfo(person.id) },
            person.muted ? { icon: "notifications", text: qsTr("Unmute status"), run: () => Core.send({ do: "mute_status", person: person.id, on: false }) }
                         : { icon: "mute", text: qsTr("Mute status"), run: () => Ui.dialog("muteStatus", person) }
        ], item, x, y)
    }
    function add(item, x, y) {
        Ui.menu([
            { icon: "image", text: qsTr("Photo"), run: () => photo.open() },
            { icon: "video", text: qsTr("Video"), run: () => video.open() },
            { icon: "mic", text: qsTr("Voice"), run: () => Ui.dialog("voiceStatus") },
            { icon: "edit", text: qsTr("Text"), run: () => Ui.dialog("textStatus") }
        ], item, x, y)
    }
    Component.onCompleted: Core.send({ do: "load_status_audience" })

    component StatusRow: Item {
        id: row
        property var person: null
        property string title
        property string text
        signal clicked()
        width: page.width
        height: 74
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
        Accessible.name: title
        Accessible.description: text
        Accessible.onPressAction: clicked()
        Keys.onReturnPressed: clicked()
        Keys.onSpacePressed: clicked()
        Rectangle { anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 } radius: 12; color: hover.hovered || row.activeFocus ? Theme.surfaceHighlight : "transparent" }
        StatusRing { x: 18; anchors.verticalCenter: parent.verticalCenter; parts: row.person ? row.person.items.length : 0; seen: row.person ? row.person.seen : 0 }
        Avatar { x: 22; anchors.verticalCenter: parent.verticalCenter; size: 42; person: row.person ? row.person.id : Core.state.me ? Core.state.me.id || "" : "" }
        Rectangle {
            x: 50
            y: 44
            width: 20
            height: 20
            radius: 10
            visible: !row.person
            color: Theme.accent
            border { width: 2; color: Theme.surface }
            Icon { anchors.centerIn: parent; iconName: "add"; size: 14; color: Theme.contentOnAccent }
        }
        Column {
            x: 84
            width: parent.width - x - 20
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Label { width: parent.width; text: row.title; size: 16 }
            Label { width: parent.width; text: row.text; size: 13.5; dim: true }
        }
        HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: row.clicked() }
        TapHandler { acceptedButtons: Qt.RightButton; enabled: !!row.person && !row.person.me; onTapped: point => page.personMenu(row.person, row, point.position.x, point.position.y) }
    }

    PageHeader {
        id: header
        title: qsTr("Status")
        actions: [
            IconButton {
                iconName: "add"
                hint: qsTr("Add status")
                onClicked: page.add(this, width, height + 4)
            },
            IconButton {
                iconName: "more"
                hint: qsTr("Menu")
                onClicked: Ui.menu([{ icon: "lock", text: qsTr("Status privacy"), run: () => Ui.dialog("audience") }], this, width, height + 4)
            }
        ]
    }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20
        Column {
            id: column
            width: parent.width
            StatusRow {
                person: page.mine
                title: qsTr("My status")
                text: page.mine ? page.mine.time : qsTr("Click to add a status update")
                onClicked: page.mine ? Ui.statusRequested(page.mine) : page.add(this, 84, 50)
            }
            EmptyNote {
                width: parent.width
                height: 320
                visible: !page.fresh.length && !page.viewed.length && !page.muted.length
                iconName: "status"
                title: qsTr("No status updates")
                text: qsTr("What your contacts post appears here for 24 hours")
            }
            SettingTitle { visible: page.fresh.length > 0; line: false; text: qsTr("Recent") }
            Repeater {
                model: page.fresh
                StatusRow { required property var modelData; person: modelData; title: modelData.name; text: modelData.time; onClicked: Ui.statusRequested(modelData) }
            }
            SettingTitle { visible: page.viewed.length > 0; line: false; text: qsTr("Viewed") }
            Repeater {
                model: page.viewed
                StatusRow { required property var modelData; person: modelData; title: modelData.name; text: modelData.time; onClicked: Ui.statusRequested(modelData) }
            }
            Item {
                width: parent.width
                height: visible ? 48 : 0
                visible: page.muted.length > 0
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("Muted")
                Label { x: 24; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Muted"); size: 14; strong: true; dim: true }
                Icon { anchors { right: parent.right; rightMargin: 24; verticalCenter: parent.verticalCenter } iconName: "chevron-down"; size: 22; rotation: page.mutedOpen ? 180 : 0 }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: page.mutedOpen = !page.mutedOpen }
            }
            Repeater {
                model: page.mutedOpen ? page.muted : []
                StatusRow { required property var modelData; opacity: 0.6; person: modelData; title: modelData.name; text: modelData.time; onClicked: Ui.statusRequested(modelData) }
            }
        }
    }
    FileDialog {
        id: video
        parentWindow: Ui.window
        title: qsTr("Video")
        nameFilters: [qsTr("Videos (%1)").arg("*.mp4 *.mov *.mkv *.webm *.avi *.3gp *.m4v")]
        onAccepted: Ui.dialog("videoStatus", { path: Desktop.localFiles([selectedFile])[0] })
    }
    FileDialog {
        id: photo
        parentWindow: Ui.window
        title: qsTr("Photo")
        nameFilters: [qsTr("Photos (%1)").arg("*.jpg *.jpeg *.png *.webp *.bmp")]
        onAccepted: Ui.dialog("photoStatus", { path: Desktop.localFiles([selectedFile])[0] })
    }
}
