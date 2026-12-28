import QtQuick
import WhatsLight

// Above the text field: the message that is answered or edited
Item {
    id: bar

    property bool editing: false
    property string author
    property int colour: 0
    property string text
    property string symbol      // see Ui.symbolIcon
    property string thumbnail
    signal closed()

    height: 58

    Rectangle {
        id: ground
        anchors { fill: parent; rightMargin: 46 }
        radius: 10
        color: Theme.bubbleOverlay
        Stripe { height: parent.height; radius: ground.radius; color: bar.editing ? Theme.accent : Theme.person(bar.colour) }
        Column {
            x: 16
            width: parent.width - x - (picture.visible ? 66 : 12)
            anchors.verticalCenter: parent.verticalCenter
            spacing: 2
            Label {
                width: parent.width
                text: bar.editing ? qsTr("Edit message") : bar.author
                size: 13
                strong: true
                color: bar.editing ? Theme.link : Theme.person(bar.colour)
            }
            Row {
                width: parent.width
                spacing: 3
                Icon {
                    id: icon
                    anchors.verticalCenter: parent.verticalCenter
                    visible: iconName !== ""
                    iconName: Ui.symbolIcon(bar.symbol)
                    size: 17
                }
                Label {
                    width: parent.width - (icon.visible ? icon.width + parent.spacing : 0)
                    text: bar.text.replace(/\s+/g, " ")
                    size: 13.5
                    dim: true
                }
            }
        }
        Image {
            id: picture
            anchors.right: parent.right
            width: 58
            height: 58
            visible: bar.thumbnail
            source: Pictures.preview(bar.thumbnail, Math.round(ground.radius * Screen.devicePixelRatio), Pictures.Right)
            sourceSize: Qt.size(Math.round(58 * Screen.devicePixelRatio), Math.round(58 * Screen.devicePixelRatio))
        }
    }
    IconButton {
        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
        iconName: "close"
        tint: Theme.contentDim
        hint: qsTr("Cancel")
        onClicked: bar.closed()
    }
}
