import QtQuick
import WhatsLight

// One line of settings: an icon, a title with a second line, and at the right what is set, a button, a switch or an arrow.
// What only some lines have is made for those alone, or a page full of them would open noticeably later.
Item {
    id: line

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
    // A button for something else than the line itself. With an icon the words are its hint.
    property string action
    property string actionIcon
    property bool actionReady: true
    property int margin: 10
    signal clicked()
    signal acted()

    // Shows which line somebody looked for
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
        anchors { fill: parent; leftMargin: line.margin; rightMargin: line.margin }
        radius: 12
        color: hover.hovered ? Theme.surfaceHighlight : "transparent"
        border { width: line.activeFocus ? 2 : 0; color: Theme.accent }
    }
    Rectangle {
        id: shine
        anchors { fill: parent; leftMargin: line.margin; rightMargin: line.margin }
        radius: 12
        color: Theme.accentDim
        opacity: 0
        SequentialAnimation {
            id: light
            NumberAnimation { target: shine; property: "opacity"; to: 1; duration: Theme.time(150) }
            PauseAnimation { duration: 900 }
            NumberAnimation { target: shine; property: "opacity"; to: 0; duration: Theme.time(500) }
        }
    }
    Icon {
        x: line.margin + 16
        anchors.verticalCenter: parent.verticalCenter
        visible: line.iconName && !line.choice
        iconName: line.iconName
        color: line.danger ? Theme.negative : Theme.contentDim
    }
    Lazy {
        x: line.margin + 18
        anchors.verticalCenter: parent.verticalCenter
        wanted: line.choice
        sourceComponent: CheckMark { round: true; checked: line.on }
    }
    Column {
        id: words
        x: line.margin + (line.iconName || line.choice ? 60 : 16)
        width: parent.width - x - line.margin - 16 - (tail.width ? tail.width + 14 : 0)
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { width: parent.width; text: line.title; size: 15.5; wrapMode: Text.Wrap; color: line.danger ? Theme.negative : Theme.content }
        Label { width: parent.width; visible: text; text: line.text; size: 13.5; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Lazy {
            width: parent.width
            height: 12
            wanted: line.progress >= 0
            sourceComponent: Item {
                ProgressLine {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    progress: Math.max(0, line.progress)
                    Behavior on progress { NumberAnimation { duration: 90 } }
                }
            }
        }
    }
    Row {
        id: tail
        anchors { right: parent.right; rightMargin: line.margin + (line.arrow ? 8 : 16); verticalCenter: parent.verticalCenter }
        spacing: 8
        Label {
            anchors.verticalCenter: parent.verticalCenter
            visible: text !== ""
            width: Math.min(implicitWidth, line.width * 0.42)
            text: line.value
            size: 14
            dim: true
        }
        Rectangle { anchors.verticalCenter: parent.verticalCenter; visible: line.swatch !== ""; width: 20; height: 20; radius: 10; color: line.swatch || "transparent" }
        Lazy {
            anchors.verticalCenter: parent.verticalCenter
            wanted: line.action !== "" && !line.actionIcon
            sourceComponent: PushButton {
                enabled: line.actionReady
                implicitHeight: 32
                leftPadding: 0
                rightPadding: 0
                implicitWidth: 28 + words_.implicitWidth
                outlined: true
                text: line.action
                Accessible.name: line.action + " " + line.title
                onClicked: line.acted()
                Label { id: words_; visible: false; text: line.action; size: 14; strong: true }
            }
        }
        Lazy {
            anchors.verticalCenter: parent.verticalCenter
            wanted: line.actionIcon !== ""
            sourceComponent: IconButton {
                enabled: line.actionReady
                iconName: line.actionIcon
                iconSize: 22
                tint: Theme.contentDim
                hint: line.action
                onClicked: line.acted()
            }
        }
        Lazy {
            anchors.verticalCenter: parent.verticalCenter
            wanted: line.toggles
            sourceComponent: Toggle {
                checkable: false
                // The line speaks for it
                focusPolicy: Qt.NoFocus
                Accessible.ignored: true
                checked: line.on
                enabled: line.available
                onClicked: line.clicked()
            }
        }
        Icon { anchors.verticalCenter: parent.verticalCenter; visible: line.arrow; iconName: "chevron-right"; size: 22; color: Theme.contentDim }
    }
    HoverHandler { id: hover; enabled: line.available; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: line.available; onTapped: line.clicked() }
}
