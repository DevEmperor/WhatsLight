import QtQuick
import WhatsLight

// Below a message that waits to be sent: how long it still does, and the ways to end that
Rectangle {
    id: bar

    property string messageId
    property var held: ({})
    property real rest: 0 // milliseconds

    function look() { rest = Math.max(0, (held.ends || 0) - Date.now()) }
    onHeldChanged: look()

    implicitWidth: words.implicitWidth + 16
    implicitHeight: 24
    radius: 12
    color: Theme.bubbleIncoming

    Timer { running: bar.visible && bar.rest > 0; interval: 100; repeat: true; onTriggered: bar.look() }

    component Action: Label {
        id: action
        signal clicked()
        anchors.verticalCenter: parent.verticalCenter
        size: 12.5
        strong: true
        color: Theme.link
        font.underline: over.hovered
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: clicked()
        HoverHandler { id: over; margin: 4; cursorShape: Qt.PointingHandCursor }
        TapHandler { margin: 4; onTapped: action.clicked() }
    }

    Row {
        id: words
        x: 6
        height: parent.height
        spacing: 6
        Ring {
            anchors.verticalCenter: parent.verticalCenter
            size: 14
            thickness: 2
            percent: bar.held.wait ? bar.rest / bar.held.wait / 10 : 0
        }
        Label {
            anchors.verticalCenter: parent.verticalCenter
            // As wide as the longest of its numbers, so that nothing moves while it counts
            width: Math.max(implicitWidth, most.width)
            text: qsTr("Sends in %1 s").arg(Math.ceil(bar.rest / 1000))
            size: 12.5
            dim: true
            TextMetrics { id: most; font.pointSize: Theme.points(12.5); text: qsTr("Sends in %1 s").arg(bar.held.wait || 0) }
        }
        Item { width: 2; height: 1 }
        Action { text: qsTr("Undo"); onClicked: Core.send({ do: "unsend", id: bar.messageId }) }
        Item { width: 2; height: 1 }
        Action { text: qsTr("Send now"); onClicked: Core.send({ do: "send_now", id: bar.messageId }) }
        Item { width: 2; height: 1 }
    }
}
