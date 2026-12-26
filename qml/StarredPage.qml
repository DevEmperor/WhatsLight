import QtQuick
import WhatsLight

Item {
    PageHeader { id: header; title: qsTr("Starred messages"); back: true; onBackClicked: Ui.pop() }

    SmoothList {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: count > 0
        model: Core.starred
        delegate: StarredRow { width: ListView.view.width }
    }
    EmptyNote {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        visible: !Core.starred.count
        iconName: "star"
        title: qsTr("No starred messages")
        text: qsTr("Star a message in its menu to find it again here")
    }
}
