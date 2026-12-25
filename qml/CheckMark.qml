import QtQuick
import WhatsLight

// Box or circle that shows whether something is chosen. The row around it takes the click.
Rectangle {
    property bool checked: false
    property bool round: false

    width: 20
    height: 20
    radius: round ? 10 : 4
    color: checked && !round ? Theme.accent : "transparent"
    border { width: checked && !round ? 0 : 2; color: checked ? Theme.accent : Theme.contentDim }

    Icon {
        anchors.centerIn: parent
        visible: parent.checked && !parent.round
        iconName: "check"
        size: 17
        color: Theme.contentOnAccent
    }
    Rectangle {
        anchors.centerIn: parent
        width: 10
        height: 10
        radius: 5
        color: Theme.accent
        visible: parent.checked && parent.round
    }
}
