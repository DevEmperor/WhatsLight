import QtQuick
import WhatsLight

Item {
    id: page

    readonly property var communities: Core.state.communities || []

    PageHeader {
        id: header
        title: qsTr("Communities")
        actions: IconButton { iconName: "add"; hint: qsTr("New community"); onClicked: Ui.push("newCommunity") }
    }

    SmoothPage {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: column.height + 20

        Column {
            id: column
            width: parent.width
            Repeater {
                model: page.communities
                Column {
                    id: community
                    required property var modelData
                    width: column.width
                    PersonRow {
                        width: parent.width
                        person: community.modelData.id
                        group: true
                        title: community.modelData.name
                        text: community.modelData.text || ""
                        onClicked: Ui.push("community", { id: community.modelData.id })
                    }
                    Repeater {
                        model: community.modelData.groups
                        Item {
                            id: entry
                            required property var modelData
                            width: community.width
                            height: loader.height
                            Loader {
                                id: loader
                                width: parent.width
                                sourceComponent: entry.modelData.row ? known : other
                            }
                            Component { id: known; ChatRow { row: Object.assign({}, entry.modelData.row, { title: entry.modelData.name }); onClicked: Ui.openChat(row.id) } }
                            Component {
                                id: other
                                PersonRow {
                                    person: entry.modelData.id
                                    group: true
                                    title: entry.modelData.name
                                    text: entry.modelData.members ? qsTr("%1 members").arg(entry.modelData.members) : qsTr("Group you can join")
                                    onClicked: Ui.dialog("joinSubgroup", { community: community.modelData.id, group: entry.modelData.id, title: entry.modelData.name })
                                }
                            }
                        }
                    }
                    Rectangle { x: 20; width: parent.width - 40; height: 1; color: Theme.divider }
                }
            }
            Label {
                x: 30
                width: parent.width - 60
                topPadding: 72
                visible: !page.communities.length
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                text: qsTr("Communities bring groups together. The ones you are in appear here")
                size: 14.5
                dim: true
            }
            Item { width: 1; height: 16; visible: !page.communities.length }
            PushButton { anchors.horizontalCenter: parent.horizontalCenter; visible: !page.communities.length; text: qsTr("New community"); onClicked: Ui.push("newCommunity") }
        }
    }
}
