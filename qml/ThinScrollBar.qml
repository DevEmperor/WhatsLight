import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

ScrollBar {
    id: bar

    policy: size < 1 ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff
    minimumSize: 0.06
    padding: 2
    implicitWidth: 10
    background: null
    contentItem: Rectangle {
        implicitWidth: 6
        radius: 3
        color: Theme.dark ? Qt.rgba(1, 1, 1, 0.16) : Qt.rgba(0, 0, 0, 0.2)
        opacity: bar.active || bar.hovered ? 1 : 0.6
    }
}
