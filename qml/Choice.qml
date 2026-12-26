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
    activeFocusOnTab: true
    Accessible.role: box ? Accessible.CheckBox : Accessible.RadioButton
    Accessible.name: text
    Accessible.checkable: true
    Accessible.checked: checked
    Accessible.onPressAction: clicked()
    Accessible.onToggleAction: clicked()
    Keys.onSpacePressed: clicked()

    Rectangle { anchors { fill: parent; margins: -4 } visible: choice.activeFocus; radius: 10; color: Theme.surfaceHighlight }
    CheckMark { anchors.verticalCenter: parent.verticalCenter; round: !choice.box; checked: choice.checked }
    Label { x: 36; width: parent.width - x; anchors.verticalCenter: parent.verticalCenter; text: choice.text; size: 15 }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: choice.clicked() }
}
