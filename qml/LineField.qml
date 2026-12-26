import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Text field with a line below, for names and other short texts
TextField {
    id: field

    property bool wrong: false

    implicitHeight: 40
    Accessible.name: placeholderText
    leftPadding: 0
    rightPadding: 4
    verticalAlignment: TextInput.AlignVCenter
    font.pointSize: Theme.points(16)
    color: Theme.content
    placeholderTextColor: Theme.contentDim
    selectionColor: Theme.selection
    selectedTextColor: Theme.content
    renderType: Text.NativeRendering
    background: Item {
        Rectangle {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: field.activeFocus ? 2 : 1
            color: field.wrong ? Theme.negative : field.activeFocus ? Theme.accent : Theme.outline
        }
    }
}
