import QtQuick
import WhatsLight

// Short notices at the bottom left, one at a time, and running uploads
Column {
    id: toasts

    property string text
    property bool error: false
    property var undo: null // the request that takes back what the notice is about, or a function for another button
    property string label
    readonly property var uploads: Core.state.uploads || []

    function show(message, bad, back, name) {
        text = message
        label = name || qsTr("Undo")
        error = bad
        undo = back || null
        timer.interval = Math.max(undo ? 5000 : 3000, message.length * 60)
        timer.restart()
        Accessible.announce(message, bad ? Accessible.Assertive : Accessible.Polite)
    }

    spacing: 10
    Timer { id: timer }

    // Files that did not reach WhatsApp stay until somebody decides
    Repeater {
        model: Ui.more.failed || []
        Rectangle {
            id: lost
            required property var modelData
            width: 360
            height: 64
            radius: 12
            color: Theme.surfaceInverse
            Icon { x: 16; anchors.verticalCenter: parent.verticalCenter; iconName: "error"; size: 20; color: Theme.negative }
            Column {
                x: 48
                width: parent.width - x - 154
                anchors.verticalCenter: parent.verticalCenter
                spacing: 1
                Label { width: parent.width; text: lost.modelData.name; size: 13.5; color: Theme.contentInverse; elide: Text.ElideMiddle }
                Label { width: parent.width; text: lost.modelData.error; size: 12.5; color: Theme.contentInverse; opacity: 0.7 }
            }
            PushButton { anchors { right: parent.right; rightMargin: 44; verticalCenter: parent.verticalCenter } flat: true; ink: Theme.linkInverse; text: qsTr("Try again"); onClicked: Core.send({ do: "failed_files", id: lost.modelData.id, again: true }) }
            IconButton { anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } iconName: "close"; iconSize: 20; tint: Theme.contentInverse; hint: qsTr("Discard"); onClicked: Core.send({ do: "failed_files", id: lost.modelData.id, again: false }) }
        }
    }

    // Cutting and converting a video takes a moment
    Rectangle {
        visible: Desktop.preparing > 0
        width: 260
        height: 48
        radius: 12
        color: Theme.surfaceInverse
        Icon {
            id: wheel
            x: 16
            anchors.verticalCenter: parent.verticalCenter
            iconName: "refresh"
            size: 20
            color: Theme.accent
            RotationAnimation on rotation { running: Desktop.preparing > 0; from: 0; to: 360; duration: 900; loops: Animation.Infinite }
        }
        Label { x: 48; anchors.verticalCenter: parent.verticalCenter; text: qsTr("Preparing files…"); size: 14; color: Theme.contentInverse }
    }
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
            IconButton { anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } iconName: "close"; iconSize: 20; tint: Theme.contentInverse; hint: qsTr("Cancel"); onClicked: Core.send({ do: "cancel_upload", id: upload.modelData.id }) }
        }
    }
    Rectangle {
        width: Math.min(420, words.implicitWidth + (toasts.error ? 66 : 40)) + (back.visible ? back.width : 0)
        height: words.height + 28
        radius: 12
        color: Theme.surfaceInverse
        visible: opacity > 0
        opacity: timer.running && toasts.text ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 140 } }
        Icon { x: 16; anchors.verticalCenter: parent.verticalCenter; visible: toasts.error; iconName: "error"; size: 20; color: Theme.negative }
        Paragraph {
            id: words
            x: toasts.error ? 46 : 20
            y: 14
            width: Math.min(implicitWidth, 420 - x - 20)
            text: toasts.text
            size: 14.2
            color: Theme.contentInverse
        }
        Accessible.role: Accessible.AlertMessage
        Accessible.name: toasts.text
        TapHandler { onTapped: timer.stop() }
        PushButton {
            id: back
            anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter }
            visible: toasts.undo !== null
            flat: true
            ink: Theme.linkInverse
            text: toasts.label
            onClicked: { typeof toasts.undo === "function" ? toasts.undo() : Core.send(toasts.undo); timer.stop() }
        }
    }
}
