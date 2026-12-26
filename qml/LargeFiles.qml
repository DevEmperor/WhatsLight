import QtQuick
import WhatsLight

// The largest files on this computer. The chosen ones are deleted
Item {
    id: page

    readonly property var files: Core.state.files ? Core.state.files.large : []
    property var chosen: ({})
    readonly property var picked: files.filter(file => chosen[file.message])
    readonly property real bytes: picked.reduce((sum, file) => sum + file.bytes, 0)

    function toggle(id) {
        const next = Object.assign({}, chosen)
        next[id] ? delete next[id] : next[id] = true
        chosen = next
    }

    PageHeader {
        id: header
        title: qsTr("Large files")
        back: true
        onBackClicked: Ui.pop()
        actions: [
            IconButton {
                visible: page.files.length > 0
                iconName: "select"
                hint: page.picked.length === page.files.length ? qsTr("Choose none") : qsTr("Choose all")
                onClicked: page.chosen = page.picked.length === page.files.length ? {} : page.files.reduce((all, file) => { all[file.message] = true; return all }, {})
            }
        ]
    }
    SmoothList {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: foot.top }
        model: page.files
        delegate: Item {
            id: item
            required property var modelData
            width: ListView.view.width
            height: 72
            activeFocusOnTab: true
            Accessible.role: Accessible.CheckBox
            Accessible.name: modelData.name || modelData.title
            Accessible.description: [modelData.name ? modelData.title : "", modelData.time, modelData.size].filter(part => part).join(", ")
            Accessible.checkable: true
            Accessible.checked: !!page.chosen[modelData.message]
            Accessible.onPressAction: page.toggle(modelData.message)
            Accessible.onToggleAction: page.toggle(modelData.message)
            Keys.onSpacePressed: page.toggle(modelData.message)
            Rectangle { anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 } radius: 12; color: hover.hovered || item.activeFocus ? Theme.surfaceHighlight : "transparent" }
            CheckMark { x: 22; anchors.verticalCenter: parent.verticalCenter; checked: !!page.chosen[item.modelData.message] }
            Item {
                x: 58
                width: 50
                height: 50
                anchors.verticalCenter: parent.verticalCenter
                RoundedImage { anchors.fill: parent; visible: item.modelData.kind === "photos"; path: visible ? item.modelData.path : ""; radius: 8 }
                Rectangle {
                    anchors.fill: parent
                    visible: item.modelData.kind !== "photos"
                    radius: 8
                    color: Theme.surfaceEmphasized
                    Icon { anchors.centerIn: parent; iconName: item.modelData.video ? "video-filled" : item.modelData.kind === "audio" ? "music" : "document"; size: 24; color: Theme.contentDim }
                }
            }
            Column {
                anchors { left: parent.left; leftMargin: 122; right: size.left; rightMargin: 10; verticalCenter: parent.verticalCenter }
                Label { width: parent.width; text: item.modelData.name || item.modelData.title; size: 15.5 }
                Label { width: parent.width; text: [item.modelData.name ? item.modelData.title : "", item.modelData.time].filter(part => part).join(" • "); size: 13.5; dim: true }
            }
            Label { id: size; anchors { right: parent.right; rightMargin: 26; verticalCenter: parent.verticalCenter } text: item.modelData.size; size: 14; dim: true }
            HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: page.toggle(item.modelData.message) }
            TapHandler {
                acceptedButtons: Qt.RightButton
                onTapped: point => Ui.menu([
                    { icon: "eye", text: qsTr("Open"), run: () => ["photos", "videos"].includes(item.modelData.kind) ? Ui.viewerRequested(item.modelData.message) : Core.send({ do: "open", message: item.modelData.message }) },
                    { icon: "chats", text: qsTr("Go to message"), run: () => Ui.openChat(item.modelData.chat, item.modelData.message) }
                ], item, point.position.x, point.position.y)
            }
        }
        EmptyNote { anchors.fill: parent; visible: !page.files.length; iconName: "document"; title: qsTr("No large files"); text: qsTr("Files over 5 MB appear here, so you can delete the ones you no longer need") }
    }
    Item {
        id: foot
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: page.picked.length ? 72 : 0
        visible: height > 0
        PushButton {
            anchors.centerIn: parent
            danger: true
            text: qsTr("Delete %1").arg(Desktop.formatSize(page.bytes))
            onClicked: { Core.send({ do: "delete_files_of", messages: page.picked.map(file => file.message) }); page.chosen = ({}) }
        }
    }
}
