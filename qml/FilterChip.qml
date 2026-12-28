import QtQuick
import WhatsLight

// One of several filters or kinds in a row
Rectangle {
    id: chip

    property alias text: name.text
    property bool chosen: false
    property var dot: null // a colour before the text
    signal clicked()
    signal menuRequested(var item, real x, real y)

    width: name.implicitWidth + 24 + (dot ? 15 : 0)
    height: 32
    radius: 16
    color: chosen ? Theme.accentDim : hover.hovered ? Theme.surfaceHighlight : "transparent"
    border { width: activeFocus ? 2 : chosen ? 0 : 1; color: activeFocus ? Theme.accent : Theme.divider }
    activeFocusOnTab: true
    Accessible.role: Accessible.RadioButton
    Accessible.name: text
    Accessible.checkable: true
    Accessible.checked: chosen
    Accessible.onPressAction: clicked()
    Accessible.onToggleAction: clicked()
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Keys.onMenuPressed: menuRequested(chip, width / 2, height)

    Rectangle { visible: !!chip.dot; x: 12; width: 9; height: 9; radius: 4.5; anchors.verticalCenter: parent.verticalCenter; color: chip.dot || "transparent" }
    Label {
        id: name
        anchors { centerIn: parent; horizontalCenterOffset: chip.dot ? 7 : 0 }
        size: 14
        strong: true
        color: chip.chosen ? Theme.accentEmphasized : Theme.contentDim
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: chip.clicked() }
    TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => chip.menuRequested(chip, point.position.x, point.position.y) }
}
