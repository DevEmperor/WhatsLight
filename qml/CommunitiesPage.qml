import QtQuick
import WhatsLight

// Every community with its announcements and the two groups that had something to say last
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
        visible: page.communities.length > 0
        contentHeight: column.height

        Column {
            id: column
            width: parent.width
            Repeater {
                model: page.communities
                Column {
                    id: community
                    required property var modelData
                    required property int index
                    width: column.width
                    function show() { Ui.push("community", { id: modelData.id }) }

                    Rectangle { width: parent.width; height: 10; color: Theme.gap; visible: community.index > 0 }
                    Item { width: 1; height: 4; visible: community.index > 0 }
                    PersonRow {
                        width: parent.width
                        person: community.modelData.id
                        square: true
                        pictureSize: 49
                        strong: true
                        title: community.modelData.name
                        onClicked: community.show()
                    }
                    Rectangle { x: 83; width: parent.width - 103; height: 1; color: Theme.divider }
                    Repeater {
                        model: community.modelData.groups.filter(group => group.row).slice(0, 3)
                        CommunityGroup {
                            required property var modelData
                            width: community.width
                            group: modelData
                        }
                    }
                    Item {
                        id: all
                        width: parent.width
                        height: 52
                        activeFocusOnTab: true
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("View all groups of %1").arg(community.modelData.name)
                        Accessible.onPressAction: community.show()
                        Keys.onReturnPressed: community.show()
                        Keys.onSpacePressed: community.show()
                        Rectangle {
                            anchors { fill: parent; leftMargin: 10; rightMargin: 10; topMargin: 1; bottomMargin: 1 }
                            radius: 12
                            color: allHover.hovered ? Theme.surfaceHighlight : "transparent"
                            border { width: all.activeFocus ? 2 : 0; color: Theme.accent }
                            Icon { x: 10 + (49 - width) / 2; anchors.verticalCenter: parent.verticalCenter; iconName: "chevron-right"; color: Theme.contentDim }
                            Label { x: 73; anchors.verticalCenter: parent.verticalCenter; text: qsTr("View all"); size: 15; dim: true }
                        }
                        HoverHandler { id: allHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: community.show() }
                    }
                }
            }
        }
    }

    EmptyNote {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: !page.communities.length
        iconName: "communities"
        title: qsTr("No communities yet")
        text: qsTr("Communities bring groups together. The ones you are in appear here")
        action: qsTr("New community")
        onClicked: Ui.push("newCommunity")
    }
}
