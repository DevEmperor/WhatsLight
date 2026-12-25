import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Name of a button without text
ToolTip {
    id: hint

    property bool shown: false

    visible: shown && text
    delay: 500
    padding: 0
    y: parent ? parent.height + 6 : 0
    background: Rectangle { radius: 6; color: Theme.surfaceInverse }
    contentItem: Label {
        text: hint.text
        size: 13
        color: Theme.contentInverse
        leftPadding: 10
        rightPadding: 10
        topPadding: 5
        bottomPadding: 6
    }
}
