import QtQuick
import WhatsLight

// What a page shows as long as there is nothing on it. In a low place it takes less room, and scrolls if even that is
// too much.
Item {
    id: note

    property string iconName
    property string title
    property string text
    // What to do about it, as a button
    property string action
    signal clicked()

    readonly property bool low: height < 300

    SmoothPage {
        anchors.fill: parent
        contentHeight: column.y + column.height + 12
        interactive: contentHeight > height
        clip: interactive

        Column {
            id: column
            anchors.horizontalCenter: parent.horizontalCenter
            y: Math.max(12, Math.min(96, (note.height - height) * 0.4))
            width: Math.min(300, note.width - 48)
            spacing: note.low ? 4 : 6

            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: note.low ? 52 : 72
                height: width
                radius: width / 2
                visible: note.iconName !== ""
                color: Theme.surfaceHighlight
                Icon { anchors.centerIn: parent; iconName: note.iconName; size: note.low ? 26 : 32; color: Theme.contentDim }
            }
            Item { width: 1; height: note.low ? 2 : 8; visible: note.iconName !== "" }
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
            Item { width: 1; height: note.low ? 4 : 8; visible: note.action !== "" }
            PushButton { anchors.horizontalCenter: parent.horizontalCenter; visible: note.action !== ""; text: note.action; onClicked: note.clicked() }
        }
    }
}
