import QtQuick
import WhatsLight

// A person in a list, optionally with a box to choose them
Item {
    id: item

    property string person
    property string title
    property string text
    property string note // on the right, for example "Group admin"
    property bool group: false
    property bool strong: false
    property alias square: avatar.square // a community
    property alias tinted: avatar.tinted
    property alias pictureSize: avatar.size
    property alias symbol: avatar.symbol // for somebody without a picture
    property bool verified: false
    property bool choosing: false
    property bool checked: false
    property string iconName // instead of a picture, for "New group" and the like
    property int margin: 10
    property alias file: avatar.file // a picture that is known already
    property alias version: avatar.version
    signal clicked()
    signal menuWanted(real x, real y, var from)

    height: 68
    activeFocusOnTab: true
    Accessible.role: choosing ? Accessible.CheckBox : Accessible.Button
    Accessible.name: title
    Accessible.description: [text, item.note].filter(part => part).join(", ")
    Accessible.checkable: choosing
    Accessible.checked: checked
    Accessible.onPressAction: clicked()
    Accessible.onToggleAction: clicked()
    Keys.onReturnPressed: clicked()
    Keys.onSpacePressed: clicked()
    Keys.onMenuPressed: menuWanted(width / 2, height / 2, item)

    Rectangle {
        anchors { fill: parent; leftMargin: item.margin; rightMargin: item.margin; topMargin: 1; bottomMargin: 1 }
        radius: 12
        color: hover.hovered ? Theme.surfaceHighlight : "transparent"
        border { width: item.activeFocus ? 2 : 0; color: Theme.accent }

        CheckMark {
            id: box
            x: 12
            anchors.verticalCenter: parent.verticalCenter
            visible: item.choosing
            checked: item.checked
        }
        Avatar {
            id: avatar
            x: item.choosing ? 46 : 10
            anchors.verticalCenter: parent.verticalCenter
            visible: !item.iconName
            size: 46
            person: item.iconName ? "" : item.person
            group: item.group
        }
        Rectangle {
            x: 10
            anchors.verticalCenter: parent.verticalCenter
            visible: item.iconName
            width: 46
            height: 46
            radius: 23
            color: Theme.accent
            Icon { anchors.centerIn: parent; iconName: item.iconName; color: Theme.contentOnAccent }
        }
        Column {
            anchors { left: avatar.right; leftMargin: 14; right: note.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
            spacing: 1
            Item {
                width: parent.width
                height: name.height
                Label { id: name; width: Math.min(implicitWidth, parent.width - (item.verified ? 22 : 0)); text: item.title; size: 16; strong: item.strong }
                Icon { anchors { left: name.right; leftMargin: 5; verticalCenter: name.verticalCenter } visible: item.verified; iconName: "verified"; size: 16; color: Theme.accent }
            }
            Label { width: parent.width; visible: text; text: item.text; size: 13.5; dim: true; maximumLineCount: 1 }
        }
        Rectangle {
            id: note
            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
            width: noteText.text ? noteText.implicitWidth + 12 : 0
            height: 20
            radius: 4
            color: noteText.text ? Theme.accentDim : "transparent"
            Label { id: noteText; anchors.centerIn: parent; text: item.note; size: 12; color: Theme.accentEmphasized }
        }
        HoverHandler { id: hover }
        TapHandler { onTapped: item.clicked() }
        TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => item.menuWanted(point.position.x, point.position.y, parent) }
    }
}
