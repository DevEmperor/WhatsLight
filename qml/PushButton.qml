import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Button with text. "flat" has no ground, "outlined" a line around it.
AbstractButton {
    id: button

    property bool flat: false
    property bool outlined: false
    property bool danger: false
    property string iconName
    readonly property color main: danger ? Theme.negative : Theme.accent
    property color ink: flat || outlined ? (danger ? Theme.negative : Theme.link)
                                         : (danger ? "white" : Theme.contentOnAccent)

    // Not while a menu above disables everything
    readonly property bool off: !enabled && !(parent && !parent.enabled)
    readonly property bool plain: flat || outlined
    readonly property color shown: off && !plain ? Theme.contentDim : ink

    // A click leaves the cursor in the text field
    focusPolicy: Qt.TabFocus
    implicitHeight: 40
    implicitWidth: row.implicitWidth + (flat ? 28 : 48)
    opacity: off ? (plain ? 0.4 : 0.7) : 1

    background: Rectangle {
        radius: height / 2
        color: button.plain ? "transparent" : button.off ? Theme.surfaceHighlight : button.main
        border { width: button.outlined ? 1 : 0; color: Theme.outline }
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: button.down ? Theme.surfacePressed : button.plain ? Theme.surfaceHighlight : Qt.rgba(0, 0, 0, 0.08)
            visible: button.down || button.hovered || button.visualFocus
        }
    }
    contentItem: Item {
        Row {
            id: row
            anchors.centerIn: parent
            spacing: 8
            Icon {
                anchors.verticalCenter: parent.verticalCenter
                visible: button.iconName
                iconName: button.iconName
                size: 20
                color: button.shown
            }
            Label {
                text: button.text
                size: 14
                strong: true
                color: button.shown
            }
        }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
}
