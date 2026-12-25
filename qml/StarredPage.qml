import QtQuick
import WhatsLight

Item {
    PageHeader { id: header; title: qsTr("Starred messages"); back: true; onBackClicked: Ui.pop() }

    SmoothList {
        anchors { top: header.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        model: Core.starred
        delegate: ChatRow {
            width: ListView.view.width
            plain: true
            onClicked: Ui.openChat(row.id, row.message)
        }
        Label {
            anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 72 }
            width: parent.width - 60
            visible: !Core.starred.count
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: qsTr("No starred messages")
            size: 14.5
            dim: true
        }
    }
}
