import QtQuick
import WhatsLight

// Round button on the dark ground of a call. "strong" is white, for something out of the ordinary such as a muted
// microphone. With "choices" there is an arrow beside it that opens a menu.
Item {
    id: button

    property alias iconName: main.iconName
    property alias hint: main.hint
    property string name: hint // if the words already stand beside it
    property bool strong: false
    property bool choices: false
    property bool small: false
    property color ground: strong ? "white" : Qt.rgba(1, 1, 1, 0.14)
    property real level: 0 // how loud the microphone is
    signal clicked()
    signal chosen(var item)

    implicitWidth: main.width + (choices ? arrow.width - 6 : 0)
    implicitHeight: small ? 42 : 52

    Rectangle {
        anchors.fill: parent
        visible: button.choices
        radius: height / 2
        color: Qt.rgba(1, 1, 1, 0.08)
    }
    Rectangle {
        anchors { fill: main; margins: -3 }
        visible: button.level > 0.02
        radius: height / 2
        color: "transparent"
        border { width: 3; color: Qt.rgba(33 / 255, 192 / 255, 99 / 255, Math.min(1, 0.25 + button.level)) }
    }
    IconButton {
        id: main
        width: height
        height: button.height
        iconSize: button.small ? 22 : 25
        tint: button.strong ? "#0a0a0a" : "white"
        fill: button.ground
        Accessible.name: button.name
        onClicked: button.clicked()
    }
    IconButton {
        id: arrow
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        visible: button.choices
        width: 34
        height: button.height
        iconSize: 20
        iconName: "chevron-down"
        tint: "white"
        rotation: 180
        Accessible.name: qsTr("Choose a device")
        onClicked: button.chosen(arrow)
    }
}
