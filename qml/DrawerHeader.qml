import QtQuick
import WhatsLight

Item {
    id: header

    property string title
    property bool back: false
    signal closed()

    width: parent ? parent.width : 0
    height: Theme.headerHeight

    IconButton {
        x: 14
        anchors.verticalCenter: parent.verticalCenter
        iconName: header.back ? "arrow-back" : "close"
        hint: header.back ? qsTr("Back") : qsTr("Close")
        onClicked: header.closed()
    }
    Label { x: 68; width: parent.width - x - 14; anchors.verticalCenter: parent.verticalCenter; text: header.title; size: 16; strong: true; Accessible.role: Accessible.Heading; Accessible.name: text }
}
