import QtQuick
import WhatsLight

// Length and loudness while a voice message is recorded
Item {
    id: bar

    property var recording: null

    height: 40

    IconButton {
        id: cancel
        iconName: "delete"
        tint: Theme.contentDim
        hint: qsTr("Delete")
        onClicked: Core.send({ do: "cancel_recording" })
    }
    Rectangle {
        id: dot
        anchors { left: cancel.right; leftMargin: 14; verticalCenter: parent.verticalCenter }
        width: 10
        height: 10
        radius: 5
        color: Theme.negative
        SequentialAnimation on opacity {
            running: bar.visible
            loops: Animation.Infinite
            NumberAnimation { to: 0.2; duration: 500 }
            NumberAnimation { to: 1; duration: 500 }
        }
    }
    Label {
        id: time
        anchors { left: dot.right; leftMargin: 10; verticalCenter: parent.verticalCenter }
        width: 48
        text: bar.recording ? (bar.recording.ready ? Ui.clock(bar.recording.seconds) : "…") : ""
        size: 15
    }
    Item {
        anchors { left: time.right; leftMargin: 10; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
        height: 30
        clip: true
        Row {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            height: parent.height
            spacing: 2
            Repeater {
                model: bar.recording ? bar.recording.levels : []
                Rectangle {
                    required property int modelData
                    anchors.verticalCenter: parent.verticalCenter
                    width: 3
                    height: Math.max(3, modelData * 0.3)
                    radius: 1.5
                    color: Theme.contentDim
                }
            }
        }
    }
}
