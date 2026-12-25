import QtQuick
import WhatsLight

// One line of settings, with an icon, a second line, a switch or an arrow
Item {
    id: item

    property string iconName
    property string title
    property string text
    property string value
    property bool danger: false
    property bool arrow: false
    property bool toggles: false
    property bool on: false
    property bool available: true
    property int margin: 10
    signal clicked()

    width: parent ? parent.width : 0
    height: Math.max(56, words.implicitHeight + 24)
    opacity: available ? 1 : 0.45

    Rectangle {
        anchors { fill: parent; leftMargin: item.margin; rightMargin: item.margin }
        radius: 12
        color: hover.hovered ? Theme.surfaceHighlight : "transparent"
    }
    Icon {
        x: item.margin + 16
        anchors.verticalCenter: parent.verticalCenter
        visible: item.iconName
        iconName: item.iconName
        color: item.danger ? Theme.negative : Theme.contentDim
    }
    Column {
        id: words
        x: item.margin + (item.iconName ? 60 : 16)
        width: parent.width - x - item.margin - 16 - (item.toggles ? 54 : item.value ? valueText.implicitWidth + 16 : item.arrow ? 30 : 0)
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { width: parent.width; text: item.title; size: 15.5; wrapMode: Text.Wrap; color: item.danger ? Theme.negative : Theme.content }
        Label { width: parent.width; visible: text; text: item.text; size: 13.5; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
    }
    Label {
        id: valueText
        anchors { right: parent.right; rightMargin: item.margin + 16; verticalCenter: parent.verticalCenter }
        text: item.value
        size: 14
        dim: true
    }
    Toggle {
        anchors { right: parent.right; rightMargin: item.margin + 16; verticalCenter: parent.verticalCenter }
        visible: item.toggles
        checkable: false
        checked: item.on
        enabled: item.available
        onClicked: item.clicked()
    }
    Icon {
        anchors { right: parent.right; rightMargin: item.margin + 12; verticalCenter: parent.verticalCenter }
        visible: item.arrow && !item.value
        iconName: "chevron-right"
        size: 22
    }
    HoverHandler { id: hover; enabled: item.available; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: item.available; onTapped: item.clicked() }
}
