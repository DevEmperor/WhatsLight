import QtQuick
import WhatsLight

// Pinned messages below the header. A click goes to the message and shows the next one.
Rectangle {
    id: bar

    readonly property var pins: Ui.chat ? Ui.chat.pins || [] : []
    property int current: 0
    readonly property var pin: pins[Math.min(current, pins.length - 1)] || null

    height: pin ? 50 : 0
    visible: pin !== null
    color: Theme.surface
    Accessible.role: Accessible.Button
    Accessible.name: pin ? qsTr("Pinned: %1").arg(pin.text) : ""
    Accessible.onPressAction: go()
    function go() {
        Core.send({ do: "go_to", message: pin.message })
        current = (current + 1) % pins.length
    }

    Rectangle { width: parent.width; height: 1; color: Theme.divider }
    Column {
        x: 12
        anchors.verticalCenter: parent.verticalCenter
        spacing: 3
        visible: bar.pins.length > 1
        Repeater {
            model: bar.pins.length
            Rectangle {
                required property int index
                width: 3
                height: (36 - 3 * (bar.pins.length - 1)) / bar.pins.length
                radius: 1.5
                color: index === bar.current ? Theme.accent : Theme.contentDisabled
            }
        }
    }
    Icon { x: 26; anchors.verticalCenter: parent.verticalCenter; iconName: "pin-filled"; size: 18 }
    Label {
        x: 56
        width: parent.width - x - 60
        anchors.verticalCenter: parent.verticalCenter
        text: bar.pin ? bar.pin.text : ""
        size: 14.2
    }
    IconButton {
        anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
        width: 34
        height: 34
        iconName: "chevron-down"
        iconSize: 20
        tint: Theme.contentDim
        hint: qsTr("Menu")
        onClicked: {
            const message = bar.pin.message
            Ui.menu([
                { icon: "pin", text: qsTr("Unpin"), run: () => Core.send({ do: "pin_message", message: message, on: false }) },
                { icon: "chats", text: qsTr("Go to message"), run: () => Core.send({ do: "go_to", message: message }) }
            ], this, width, height)
        }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: bar.go() }
}
