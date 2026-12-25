import QtQuick
import WhatsLight

// One of several answers in a dialog
Item {
    id: choice

    property string text
    property bool checked: false
    property bool box: false // several can be chosen
    signal clicked()

    width: parent ? parent.width : 0
    height: 42
    CheckMark { anchors.verticalCenter: parent.verticalCenter; round: !choice.box; checked: choice.checked }
    Label { x: 36; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter; text: choice.text; size: 15 }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: choice.clicked() }
}
