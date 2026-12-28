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
    // Several lines, in a large field with buttons below
    property bool long: false
    signal saved(string text)

    function edit() {
        editing = true
        if (long) {
            box.item.text = text
            box.item.write()
        } else {
            field.text = text
            field.forceActiveFocus()
        }
    }
    function save() {
        const now = (long ? box.item.text : field.text).trim()
        editing = false
        if (now !== text)
            saved(now)
    }

    width: parent ? parent.width : 0
    height: Math.max(68, words.implicitHeight + 24)

    Icon { x: 26; anchors.verticalCenter: parent.verticalCenter; visible: line.iconName; iconName: line.iconName }
    Column {
        id: words
        x: line.iconName ? 70 : 26
        width: parent.width - x - (line.long && line.editing ? 26 : 64)
        anchors.verticalCenter: parent.verticalCenter
        spacing: line.long && line.editing ? 8 : 2
        Label { text: line.title; size: 13; dim: true; visible: text }
        Label { width: parent.width; visible: !line.editing; text: line.text; size: 15.5; wrapMode: Text.Wrap; elide: Text.ElideNone; lineHeight: lineCount > 1 ? 1.12 : 1 }
        LineField {
            id: field
            width: parent.width
            height: 34
            visible: line.editing && !line.long
            maximumLength: line.most
            Accessible.name: line.title
            onAccepted: line.save()
            Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape
            Keys.onEscapePressed: line.editing = false
        }
        Loader {
            id: box
            width: parent.width
            active: line.editing && line.long
            visible: active
            sourceComponent: TextBox {
                least: 7
                most: 16
                maximumLength: line.most
                name: line.title
                onAccepted: line.save()
                Keys.onShortcutOverride: event => event.accepted = event.key === Qt.Key_Escape
                Keys.onEscapePressed: line.editing = false
            }
        }
        Row {
            anchors.right: parent.right
            visible: line.editing && line.long
            spacing: 4
            PushButton { flat: true; text: qsTr("Cancel"); onClicked: line.editing = false }
            PushButton { text: qsTr("Save"); onClicked: line.save() }
        }
    }
    IconButton {
        // Beside the first line of a longer text
        anchors { right: parent.right; rightMargin: 16; top: parent.top; topMargin: Math.min(18, (parent.height - height) / 2) }
        visible: line.editable && !(line.long && line.editing)
        iconName: line.editing ? "check" : "edit"
        iconSize: 20
        tint: Theme.contentDim
        hint: line.editing ? qsTr("Save") : qsTr("Edit")
        Accessible.name: line.editing ? qsTr("Save") : qsTr("Edit %1").arg(line.title)
        onClicked: line.editing ? line.save() : line.edit()
    }
}
