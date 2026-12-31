import QtQuick
import WhatsLight

// Round picture of a person or group, or a figure on a coloured ground if they have none. Communities are square.
Item {
    id: avatar

    property alias person: source.person
    property int size: 49
    property bool group: false
    property bool square: false
    // Stands for something of the app, like the announcements of a community
    property bool tinted: false
    property string symbol: square ? "communities-filled" : group ? "group-filled" : "person-filled"
    // A picture that is known already, instead of asking for the one of a person
    property string file
    property int version: 0
    readonly property real corner: square ? size * 0.29 : size / 2
    property real sharpness: Screen.devicePixelRatio

    width: size
    height: size

    // The usual picture has 96 pixels
    PersonPicture {
        id: source
        large: avatar.size > 60 && avatar.size * avatar.sharpness > 96
        radius: avatar.square ? Math.round(avatar.corner * avatar.sharpness) : -1
    }

    Rectangle {
        anchors.fill: parent
        radius: avatar.corner
        color: avatar.tinted ? Theme.accentDim : Theme.dark ? "#2e3133" : "#dfe5e7"
        visible: picture.status !== Image.Ready
        Icon {
            anchors.centerIn: parent
            iconName: avatar.symbol
            size: Math.round(avatar.size * (avatar.tinted ? 0.5 : 0.62))
            color: avatar.tinted ? Theme.accentEmphasized : Theme.dark ? "#8f9699" : "#ffffff"
        }
    }
    Image {
        id: picture
        anchors.fill: parent
        source: avatar.file ? Pictures.file(avatar.file, source.radius, avatar.version) : source.url
        sourceSize: Qt.size(avatar.size * avatar.sharpness, avatar.size * avatar.sharpness)
        asynchronous: true
        retainWhileLoading: source.large
    }
}
