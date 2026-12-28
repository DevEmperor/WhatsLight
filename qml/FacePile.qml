import QtQuick
import WhatsLight

// Small pictures of people that lie over each other. A ring in the colour of the ground keeps them apart.
Item {
    id: pile

    property var people: []      // ids
    property int size: 18
    property int overlap: 7
    property int ring: 1
    property color ground: Theme.surface

    implicitWidth: people.length ? size + (people.length - 1) * (size - overlap) : 0
    implicitHeight: size

    Repeater {
        model: pile.people
        Rectangle {
            required property string modelData
            required property int index
            x: index * (pile.size - pile.overlap) - pile.ring
            y: -pile.ring
            z: -index
            width: pile.size + 2 * pile.ring
            height: width
            radius: width / 2
            color: pile.ground
            Avatar { anchors.centerIn: parent; size: pile.size; person: parent.modelData }
        }
    }
}
