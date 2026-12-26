import QtQuick

// Darkens the lower edge of a picture, for the white time on it
Rectangle {
    anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
    height: 28
    radius: 6
    topLeftRadius: 0
    topRightRadius: 0
    gradient: Gradient {
        GradientStop { position: 0; color: "transparent" }
        GradientStop { position: 1; color: Qt.rgba(11 / 255, 20 / 255, 26 / 255, 0.5) }
    }
}
