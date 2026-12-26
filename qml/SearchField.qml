import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

TextField {
    id: field

    // Something to end with Escape
    property bool busy: text !== ""
    signal cleared()

    implicitHeight: 38
    Accessible.name: placeholderText
    leftPadding: 44
    rightPadding: text ? 40 : 14
    verticalAlignment: TextInput.AlignVCenter
    font.pointSize: Theme.points(14.5)
    color: Theme.content
    placeholderTextColor: Theme.contentDim
    selectionColor: Theme.selection
    selectedTextColor: Theme.content
    renderType: Text.NativeRendering
    background: Rectangle {
        radius: height / 2
        color: Theme.surfaceEmphasized
        border { width: field.activeFocus ? 2 : 0; color: Theme.accent }
    }
    Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape && busy
    Keys.onEscapePressed: event => {
        if (!busy) {
            event.accepted = false
            return
        }
        clear()
        cleared()
    }

    Icon {
        x: 14
        anchors.verticalCenter: parent.verticalCenter
        iconName: "search"
        size: 20
    }
    IconButton {
        anchors { right: parent.right; rightMargin: 4; verticalCenter: parent.verticalCenter }
        width: 30
        height: 30
        visible: field.text
        iconName: "close"
        iconSize: 18
        tint: Theme.contentDim
        hint: qsTr("Clear search")
        focusPolicy: Qt.NoFocus
        onClicked: { field.clear(); field.cleared(); field.forceActiveFocus() }
    }
}
