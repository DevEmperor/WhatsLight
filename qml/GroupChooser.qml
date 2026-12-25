import QtQuick
import WhatsLight

// The groups we run ourselves, to put them into a community
Item {
    id: chooser

    property var chosen: ({})
    readonly property var chosenIds: Object.keys(chosen)
    readonly property var groups: Ui.more.ownGroups || []

    function toggle(id) {
        const next = Object.assign({}, chosen)
        next[id] ? delete next[id] : next[id] = true
        chosen = next
    }

    SearchField { id: field; anchors { left: parent.left; right: parent.right; leftMargin: 20; rightMargin: 20 } visible: chooser.groups.length > 6; height: visible ? 40 : 0; placeholderText: qsTr("Search groups") }
    SmoothList {
        id: list
        anchors { top: field.bottom; topMargin: 8; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: chooser.groups.filter(group => group.name.toLowerCase().includes(field.text.trim().toLowerCase()))
        delegate: PersonRow {
            required property var modelData
            width: ListView.view.width
            person: modelData.id
            group: true
            title: modelData.name
            text: qsTr("%1 members").arg(modelData.count)
            choosing: true
            checked: !!chooser.chosen[modelData.id]
            onClicked: chooser.toggle(modelData.id)
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 40 }
            width: parent.width - 60
            visible: !list.count
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: qsTr("Only groups you are an admin of can be added, and only if they are in no other community")
            size: 14
            dim: true
        }
    }
}
