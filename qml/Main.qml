import QtQuick
import Homilia

Window {
    id: window

    required property TimelineSource chat
    property string themeName

    Component.onCompleted: {
        if (themeName)
            Theme.mode = themeName === "dark" ? Theme.Dark : Theme.Light
    }

    width: 1280
    height: 800
    minimumWidth: 748
    minimumHeight: 512
    title: "Homilia"
    color: Theme.wallpaper

    Conversation {
        anchors.fill: parent
        source: window.chat
    }
}
