import QtQuick
import WhatsLight

// Somebody is writing or recording
Item {
    id: row

    required property MessageData message

    implicitHeight: 46

    readonly property int side: width < 460 ? 42 : 63 // as beside the bubbles

    Avatar { x: row.side - 38; size: 28; visible: Ui.chat !== null && Ui.chat.group; person: row.message.sender }
    Rectangle {
        x: row.side
        width: 62
        height: 34
        radius: Theme.bubbleRadius
        color: Theme.bubbleIncoming

        Icon { anchors.centerIn: parent; visible: !!row.message.extra.recording; iconName: "mic-filled"; size: 20; color: Theme.accent }
        Row {
            anchors.centerIn: parent
            visible: !row.message.extra.recording
            spacing: 4
            Repeater {
                model: 3
                Rectangle {
                    id: dot
                    required property int index
                    width: 7
                    height: 7
                    radius: 3.5
                    color: Theme.contentDim
                    opacity: 0.4
                    SequentialAnimation on opacity {
                        running: row.visible
                        loops: Animation.Infinite
                        PauseAnimation { duration: dot.index * 160 }
                        NumberAnimation { to: 1; duration: 240 }
                        NumberAnimation { to: 0.4; duration: 240 }
                        PauseAnimation { duration: 640 - dot.index * 160 }
                    }
                }
            }
        }
    }
}
