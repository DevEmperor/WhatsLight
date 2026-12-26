import QtQuick
import WhatsLight

// A text with a pencil that turns into a field
Item {
    id: line

    property string iconName
    property string title
    property string text
    property int most: 100
    property bool editable: true
    property bool editing: false
    signal saved(string text)

    function save() {
        editing = false
        if (field.text.trim() !== text)
            saved(field.text.trim())
    }

    width: parent ? parent.width : 0
    height: Math.max(68, words.implicitHeight + 24)

    Icon { x: 26; anchors.verticalCenter: parent.verticalCenter; visible: line.iconName; iconName: line.iconName }
    Column {
        id: words
        x: line.iconName ? 70 : 26
        width: parent.width - x - 64
        anchors.verticalCenter: parent.verticalCenter
        spacing: 2
        Label { text: line.title; size: 13; dim: true; visible: text }
        Label { width: parent.width; visible: !line.editing; text: line.text; size: 15.5; wrapMode: Text.Wrap; elide: Text.ElideNone }
        LineField {
            id: field
            width: parent.width
            height: 34
            visible: line.editing
            maximumLength: line.most
            Accessible.name: line.title
            onAccepted: line.save()
            Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape
            Keys.onEscapePressed: line.editing = false
        }
    }
    IconButton {
        anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
        visible: line.editable
        iconName: line.editing ? "check" : "edit"
        iconSize: 20
        tint: Theme.contentDim
        hint: line.editing ? qsTr("Save") : qsTr("Edit")
        Accessible.name: line.editing ? qsTr("Save") : qsTr("Edit %1").arg(line.title)
        onClicked: {
            if (line.editing)
                return line.save()
            field.text = line.text
            line.editing = true
            field.forceActiveFocus()
        }
    }
}
