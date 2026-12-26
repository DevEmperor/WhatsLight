import QtQuick
import WhatsLight

// A place on the map. No map is loaded, that would tell its owner where the place is; a click opens it in the browser.
Bubble {
    id: row

    readonly property var place: message.extra
    readonly property bool named: !!(place.name || place.address)

    paddingTop: 3
    paddingRight: 3
    paddingBottom: named ? 8 : 3
    paddingLeft: 3
    metaBottom: named ? 3 : 6
    pictureCorner: true
    contentWidth: Math.min(maximumContentWidth, 330)
    contentHeight: 130 + (named ? words.implicitHeight + 22 : 0)

    Rectangle {
        width: parent.width
        height: 130
        radius: 6
        color: Theme.dark ? "#26343a" : "#dfe9e2"
        clip: true

        Repeater {
            model: 5
            Rectangle {
                required property int index
                x: -40 + index * 86
                y: -40
                width: index % 2 ? 5 : 9
                height: 260
                rotation: 24
                color: Theme.dark ? "#34464d" : "#ffffff"
            }
        }
        Rectangle { y: 78; x: -20; width: parent.width + 40; height: 8; rotation: -7; color: Theme.dark ? "#34464d" : "#ffffff" }
        Icon {
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -8
            iconName: "location-filled"
            size: 42
            color: row.place.live ? Theme.accent : Theme.negative
        }
        // Clipping knows no round corners, so the frame of the bubble lies on the ends of the streets
        Rectangle {
            anchors { fill: parent; margins: -6 }
            radius: 12
            color: "transparent"
            border { width: 6; color: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming }
        }
    }
    Column {
        id: words
        x: 8
        y: 136
        width: parent.width - 16
        visible: row.named
        Label { width: parent.width; visible: text; text: row.place.name || ""; size: 14.2; color: Theme.chatLink }
        Label { width: parent.width; visible: text; text: row.place.address || ""; size: 13; dim: true; wrapMode: Text.Wrap; maximumLineCount: 2 }
    }
    Item {
        anchors.fill: parent
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: row.openMap() }
        Accessible.role: Accessible.Link
        Accessible.name: qsTr("Show on the map")
        Accessible.onPressAction: row.openMap()
    }
    function openMap() {
        Core.send({ do: "open_link", link: "https://www.openstreetmap.org/?mlat=" + place.latitude + "&mlon=" + place.longitude
                    + "#map=16/" + place.latitude + "/" + place.longitude })
    }
}
