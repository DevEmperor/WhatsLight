import QtQuick
import WhatsLight

// What a chat looks like with a theme: two bubbles in front of its wallpaper
Rectangle {
    id: preview

    property string theme: "default"
    property string wallpaper: "default"
    property bool doodles: true
    // Without words, for the small pictures to choose from
    property bool small: false
    readonly property bool dark: Theme.dark
    readonly property var colours: Looks.theme(theme)[dark ? "dark" : "light"]
    readonly property bool plain: wallpaper !== "default" && !Looks.isPicture(wallpaper)

    radius: small ? 12 : 16
    color: ground.ground

    Wallpaper {
        id: ground
        anchors.fill: parent
        dark: preview.dark
        doodles: preview.doodles && !preview.small
        picture: Looks.isPicture(preview.wallpaper) ? preview.wallpaper : ""
        ground: preview.plain ? Looks.colour(preview.wallpaper, dark) : preview.colours[1]
        pattern: preview.plain ? Theme.patternOn(ground) : preview.colours[2]
    }

    component Small: Rectangle { width: parent.width * 0.58; height: 16; radius: 6 }
    Small { visible: preview.small; x: 7; y: 12; color: Theme.bubbleIncoming }
    Small { visible: preview.small; x: parent.width - width - 7; y: 34; color: preview.colours[0] }

    component Words: Rectangle {
        property alias text: words.text
        property alias time: clock.text
        visible: !preview.small
        width: words.implicitWidth + clock.implicitWidth + 28
        height: 36
        radius: 8
        Label { id: words; x: 9; anchors.verticalCenter: parent.verticalCenter; size: 14.2 }
        Label { id: clock; anchors { right: parent.right; rightMargin: 9; bottom: parent.bottom; bottomMargin: 5 } size: 11; dim: true }
    }
    Words { x: 18; y: preview.height / 2 - height - 5; color: Theme.bubbleIncoming; text: qsTr("Does it look good?"); time: "14:05" }
    Words { x: preview.width - width - 18; y: preview.height / 2 + 5; color: preview.colours[0]; text: qsTr("I like this one"); time: "14:06" }

    // Round corners, without a picture of its own for each preview
    Rectangle {
        anchors { fill: parent; margins: -6 }
        radius: preview.radius + 6
        color: "transparent"
        border { width: 6; color: Theme.surfaceElevated }
    }
}
