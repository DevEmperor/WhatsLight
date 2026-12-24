import QtQuick
import Homilia

// The messages of the open chat with floating day, scroll bar and the button to the end
Item {
    id: root

    property alias source: view.source
    readonly property alias view: view

    TimelineView {
        id: view
        objectName: "timeline"
        anchors.fill: parent
        topMargin: 12
        bottomMargin: 6

        TimelineDelegate { kind: MessageKind.Day; ChipRow {} }
        TimelineDelegate { kind: MessageKind.Unread; ChipRow {} }
        TimelineDelegate { kind: MessageKind.Notice; ChipRow {} }
        TimelineDelegate { kind: MessageKind.Text; TextRow {} }
        TimelineDelegate { kind: MessageKind.Image; ImageRow {} }
        TimelineDelegate { kind: MessageKind.Voice; VoiceRow {} }

        onScrolled: if (!atEnd) dayTimer.restart()
    }

    Chip {
        anchors.horizontalCenter: parent.horizontalCenter
        y: 12
        text: view.dayLabel
        opacity: dayTimer.running && text ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: 200 } }

        Timer { id: dayTimer; interval: 1500 }
    }

    Item {
        id: scrollBar
        anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
        width: 12
        visible: view.visibleSize < 1

        // The handle keeps a size that can be grabbed, in a chat of any length
        readonly property real handleHeight: Math.max(36, height * view.visibleSize)
        readonly property real travel: height - handleHeight
        readonly property real range: 1 - view.visibleSize

        Rectangle {
            id: handle
            anchors.horizontalCenter: parent.horizontalCenter
            width: 6
            radius: 3
            height: scrollBar.handleHeight
            y: scrollBar.range > 0 ? view.visiblePosition / scrollBar.range * scrollBar.travel : 0
            color: Theme.dark ? Qt.rgba(1, 1, 1, 0.16) : Qt.rgba(0, 0, 0, 0.2)
        }
        MouseArea {
            property real grip: 0
            anchors.fill: parent
            onPressed: mouse => {
                grip = mouse.y >= handle.y && mouse.y <= handle.y + handle.height ? mouse.y - handle.y : handle.height / 2
                move(mouse.y)
            }
            onPositionChanged: mouse => move(mouse.y)
            function move(y) {
                const position = Math.max(0, Math.min(1, (y - grip) / scrollBar.travel))
                view.scrollToFraction(position * scrollBar.range)
            }
        }
    }

    Rectangle {
        anchors { right: parent.right; bottom: parent.bottom; rightMargin: 20; bottomMargin: 16 }
        width: 42
        height: 42
        radius: 21
        color: Theme.composer
        scale: view.atEnd ? 0 : 1
        visible: scale > 0
        Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutCubic } }

        Rectangle {
            z: -1
            y: 1
            width: parent.width
            height: parent.height
            radius: 21
            color: Theme.bubbleShadow
        }
        Icon { anchors.centerIn: parent; iconName: "chevron-down" }
        TapHandler { onTapped: view.showEnd() }
        HoverHandler { cursorShape: Qt.PointingHandCursor }
    }
}
