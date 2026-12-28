import QtQuick
import WhatsLight

// Box or circle that shows whether something is chosen. The row around it takes the click.
Item {
    id: mark

    property bool checked: false
    property bool round: false  // one of several, with a dot
    property bool circle: false // with a tick like the box, for the answers of a poll
    property bool wrong: false  // chosen, but not the right answer
    // Behind the tick, which is cut out of the box
    property color tick: Theme.contentOnAccent

    width: 20
    height: 20

    // The box and its tick are one picture. Two of them would come to lie on different pixels.
    Loader {
        anchors.centerIn: parent
        active: !mark.round
        sourceComponent: Item {
            width: 24
            height: 24
            Rectangle {
                anchors.centerIn: parent
                width: 16
                height: 16
                radius: mark.circle ? 8 : 3
                color: mark.tick
                visible: full.visible && mark.tick.a > 0
                opacity: full.opacity
            }
            Icon { iconName: mark.circle ? "mark-circle-empty" : "mark-box-empty"; opacity: 1 - full.opacity; visible: opacity > 0 }
            Icon {
                id: full
                iconName: mark.wrong ? "mark-wrong" : mark.circle ? "mark-circle" : "mark-box"
                color: mark.wrong ? Theme.negative : Theme.accent
                visible: opacity > 0
                opacity: mark.checked ? 1 : 0
                Behavior on opacity { NumberAnimation { duration: Theme.time(120) } }
            }
        }
    }
    Loader {
        anchors.fill: parent
        active: mark.round
        sourceComponent: Rectangle {
            radius: width / 2
            color: "transparent"
            border { width: 2; color: mark.checked ? Theme.accent : Theme.contentDim }
            Rectangle {
                anchors.centerIn: parent
                width: 10
                height: 10
                radius: 5
                color: Theme.accent
                visible: mark.checked
            }
        }
    }
}
