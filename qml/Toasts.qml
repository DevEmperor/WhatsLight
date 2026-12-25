import QtQuick
import WhatsLight

// Short notices at the bottom left, one at a time, and running uploads
Column {
    id: toasts

    property string text
    property bool error: false
    readonly property var uploads: Core.state.uploads || []

    function show(message, bad) {
        text = message
        error = bad
        timer.interval = Math.max(3000, message.length * 60)
        timer.restart()
    }

    spacing: 10
    Timer { id: timer }

    Repeater {
        model: toasts.uploads
        Rectangle {
            id: upload
            required property var modelData
            width: 320
            height: 56
            radius: 12
            color: Theme.surfaceInverse
            Label { x: 16; y: 9; width: parent.width - 70; text: upload.modelData.name; size: 13.5; color: Theme.contentInverse; elide: Text.ElideMiddle }
            Rectangle {
                x: 16
                y: 36
                width: parent.width - 74
                height: 4
                radius: 2
                color: Qt.rgba(0.5, 0.5, 0.5, 0.5)
                Rectangle { width: parent.width * upload.modelData.percent / 100; height: 4; radius: 2; color: Theme.accent }
            }
            IconButton { anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } iconName: "close"; iconSize: 20; tint: Theme.contentInverse; onClicked: Core.send({ do: "cancel_upload", id: upload.modelData.id }) }
        }
    }
    Rectangle {
        width: Math.min(420, words.implicitWidth + (toasts.error ? 66 : 40))
        height: words.height + 28
        radius: 12
        color: Theme.surfaceInverse
        visible: opacity > 0
        opacity: timer.running && toasts.text ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 140 } }
        Icon { x: 16; anchors.verticalCenter: parent.verticalCenter; visible: toasts.error; iconName: "error"; size: 20; color: Theme.negative }
        Label {
            id: words
            x: toasts.error ? 46 : 20
            y: 14
            width: Math.min(implicitWidth, 420 - x - 20)
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            text: toasts.text
            size: 14.2
            color: Theme.contentInverse
        }
        TapHandler { onTapped: timer.stop() }
    }
}
