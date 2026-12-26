import QtQuick
import WhatsLight

// Round picture of a person or group, or a figure on a coloured ground if they have none
Item {
    id: avatar

    property alias person: source.person
    property int size: 49
    property bool group: false
    property string symbol: group ? "group-filled" : "person-filled"
    // A picture that is known already, instead of asking for the one of a person
    property string file
    property int version: 0

    width: size
    height: size

    PersonPicture { id: source }

    Rectangle {
        anchors.fill: parent
        radius: width / 2
        color: Theme.dark ? "#2e3133" : "#dfe5e7"
        visible: picture.status !== Image.Ready
        Icon {
            anchors.centerIn: parent
            iconName: avatar.symbol
            size: Math.round(avatar.size * 0.62)
            color: Theme.dark ? "#8f9699" : "#ffffff"
        }
    }
    Image {
        id: picture
        anchors.fill: parent
        source: avatar.file ? Pictures.file(avatar.file, -1, avatar.version) : source.url
        sourceSize: Qt.size(avatar.size * Screen.devicePixelRatio, avatar.size * Screen.devicePixelRatio)
        asynchronous: true
    }
}
