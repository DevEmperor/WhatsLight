import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Name of a button without text
ToolTip {
    id: hint

    property bool shown: false
    // Longer texts break their lines at this width
    property real widest: 0

    // Not below an open menu
    visible: shown && text && (!parent || parent.enabled)
    delay: 500
    padding: 0
    width: widest ? Math.min(widest, Math.ceil(implicitWidth)) : implicitWidth
    y: parent ? parent.height + 6 : 0
    background: Rectangle { radius: 6; color: Theme.surfaceInverse }
    contentItem: Label {
        text: hint.text
        wrapMode: hint.widest ? Text.Wrap : Text.NoWrap
        maximumLineCount: hint.widest ? 8 : 1
        size: 13
        color: Theme.contentInverse
        leftPadding: 10
        rightPadding: 10
        topPadding: 5
        bottomPadding: 6
    }
}
