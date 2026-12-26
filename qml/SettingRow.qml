import QtQuick
import WhatsLight

// One line of settings: an icon, a title with a second line, and at the right what is set, a button, a switch or an arrow
Item {
    id: item

    property string iconName
    property string title
    property string text
    property string value
    property string swatch // a colour that is set
    property bool danger: false
    property bool arrow: false // leads somewhere
    property bool toggles: false
    property bool choice: false // one of several, with a circle instead of the icon
    property bool on: false
    property bool available: true
    property real progress: -1 // of something that takes a while, from 0 to 1
    // A button for something else than the row itself. With an icon the words are its hint.
    property string action
    property string actionIcon
    property bool actionReady: true
    property int margin: 10
    signal clicked()
    signal acted()

    // Shows which row somebody looked for
    function lightUp() { light.restart() }

    width: parent ? parent.width : 0
    height: Math.max(56, words.implicitHeight + 24)
    opacity: available ? 1 : 0.45
    activeFocusOnTab: available
    Accessible.role: toggles ? Accessible.CheckBox : choice ? Accessible.RadioButton : Accessible.Button
    Accessible.name: title
    Accessible.description: value ? text + " " + value : text
    Accessible.checkable: toggles || choice
    Accessible.checked: on
    Accessible.focusable: available
    Accessible.onPressAction: if (available) clicked()
    Accessible.onToggleAction: if (available) clicked()
    Keys.onSpacePressed: if (available) clicked()
    Keys.onReturnPressed: if (available) clicked()

    Rectangle {
        anchors { fill: parent; leftMargin: item.margin; rightMargin: item.margin }
        radius: 12
        color: hover.hovered ? Theme.surfaceHighlight : "transparent"
        border { width: item.activeFocus ? 2 : 0; color: Theme.accent }
    }
    Rectangle {
        id: shine
        anchors { fill: parent; leftMargin: item.margin; rightMargin: item.margin }
        radius: 12
        color: Theme.accentDim
        opacity: 0
        SequentialAnimation {
            id: light
            NumberAnimation { target: shine; property: "opacity"; to: 1; duration: 150 }
            PauseAnimation { duration: 900 }
            NumberAnimation { target: shine; property: "opacity"; to: 0; duration: 500 }
        }
    }
    Icon {
        x: item.margin + 16
        anchors.verticalCenter: parent.verticalCenter
        visible: item.iconName && !item.choice
        iconName: item.iconName
        color: item.danger ? Theme.negative : Theme.contentDim
    }
    CheckMark { x: item.margin + 18; anchors.verticalCenter: parent.verticalCenter; visible: item.choice; round: true; checked: item.on }
    Column {
        id: words
        x: item.margin + (item.iconName || item.choice ? 60 : 16)
        width: parent.width - x - item.margin - 16 - (tail.width ? tail.width + 14 : 0)
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { width: parent.width; text: item.title; size: 15.5; wrapMode: Text.Wrap; color: item.danger ? Theme.negative : Theme.content }
        Label { width: parent.width; visible: text; text: item.text; size: 13.5; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Item {
            width: parent.width
            height: 12
            visible: item.progress >= 0
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width
                height: 4
                radius: 2
                color: Theme.divider
                Rectangle {
                    width: parent.width * Math.max(0, Math.min(1, item.progress))
                    height: 4
                    radius: 2
                    color: Theme.accent
                    Behavior on width { NumberAnimation { duration: 90 } }
                }
            }
        }
    }
    Row {
        id: tail
        anchors { right: parent.right; rightMargin: item.margin + (item.arrow ? 8 : 16); verticalCenter: parent.verticalCenter }
        spacing: 8
        Label {
            anchors.verticalCenter: parent.verticalCenter
            visible: text !== ""
            width: Math.min(implicitWidth, item.width * 0.42)
            text: item.value
            size: 14
            dim: true
        }
        Rectangle { anchors.verticalCenter: parent.verticalCenter; visible: item.swatch !== ""; width: 20; height: 20; radius: 10; color: item.swatch || "transparent" }
        PushButton {
            anchors.verticalCenter: parent.verticalCenter
            visible: item.action !== "" && !item.actionIcon
            enabled: item.actionReady
            height: 32
            leftPadding: 0
            rightPadding: 0
            implicitWidth: 28 + words_.implicitWidth
            outlined: true
            text: item.action
            Accessible.name: item.action + " " + item.title
            onClicked: item.acted()
            Label { id: words_; visible: false; text: item.action; size: 14; strong: true }
        }
        IconButton {
            anchors.verticalCenter: parent.verticalCenter
            visible: item.actionIcon !== ""
            enabled: item.actionReady
            iconName: item.actionIcon
            iconSize: 22
            tint: Theme.contentDim
            hint: item.action
            onClicked: item.acted()
        }
        Toggle {
            anchors.verticalCenter: parent.verticalCenter
            visible: item.toggles
            checkable: false
            // The row speaks for it
            focusPolicy: Qt.NoFocus
            Accessible.ignored: true
            checked: item.on
            enabled: item.available
            onClicked: item.clicked()
        }
        Icon { anchors.verticalCenter: parent.verticalCenter; visible: item.arrow; iconName: "chevron-right"; size: 22; color: Theme.contentDim }
    }
    HoverHandler { id: hover; enabled: item.available; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: item.available; onTapped: item.clicked() }
}
