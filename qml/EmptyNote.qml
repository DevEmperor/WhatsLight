import QtQuick
import WhatsLight

// What a page shows as long as there is nothing on it
Item {
    id: note

    property string iconName
    property string title
    property string text
    // What to do about it, as a button
    property string action
    signal clicked()

    Column {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: Math.max(24, Math.min(96, note.height * 0.16)) }
        width: Math.min(300, parent.width - 48)
        spacing: 6

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 72
            height: 72
            radius: 36
            visible: note.iconName !== ""
            color: Theme.surfaceHighlight
            Icon { anchors.centerIn: parent; iconName: note.iconName; size: 32; color: Theme.contentDim }
        }
        Item { width: 1; height: 8; visible: note.iconName !== "" }
        Paragraph {
            width: parent.width
            text: note.title
            size: 16
            strong: true
            horizontalAlignment: Text.AlignHCenter
        }
        Paragraph {
            width: parent.width
            visible: text !== ""
            text: note.text
            size: 14
            dim: true
            horizontalAlignment: Text.AlignHCenter
        }
        Item { width: 1; height: 8; visible: note.action !== "" }
        PushButton { anchors.horizontalCenter: parent.horizontalCenter; visible: note.action !== ""; text: note.action; onClicked: note.clicked() }
    }
}
