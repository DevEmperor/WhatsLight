import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Ground of every dialog: title, content, and buttons at the bottom right
Popup {
    id: dialog

    property string title
    property string text
    property string confirm
    property string cancel: qsTr("Cancel")
    property bool danger: false
    property bool ready: true
    property int wide: 480
    default property alias body: slot.data
    signal confirmed()

    function accept() {
        if (!ready || !confirm)
            return
        confirmed()
        close()
    }

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(wide, parent ? parent.width - 40 : wide)
    modal: true
    focus: true
    padding: 24
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    Overlay.modal: Rectangle { color: Theme.shade; Behavior on opacity { NumberAnimation { duration: 120 } } }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 120 }
        NumberAnimation { property: "scale"; from: 0.96; to: 1; duration: 120; easing.type: Easing.OutCubic }
    }
    exit: Transition { NumberAnimation { property: "opacity"; to: 0; duration: 90 } }
    background: Card { radius: 24 }
    onClosed: destroy(200)

    contentItem: Column {
        spacing: 16
        Keys.onReturnPressed: dialog.accept()

        Label { width: parent.width; visible: text; text: dialog.title; size: 19; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Label { width: parent.width; visible: text; text: dialog.text; size: 14.5; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Column { id: slot; width: parent.width; spacing: 6; visible: children.length > 0 }
        Row {
            anchors.right: parent.right
            topPadding: 4
            spacing: 10
            visible: dialog.confirm || dialog.cancel
            PushButton { visible: dialog.cancel; outlined: true; text: dialog.cancel; onClicked: dialog.close() }
            PushButton { visible: dialog.confirm; danger: dialog.danger; enabled: dialog.ready; text: dialog.confirm; onClicked: dialog.accept() }
        }
    }
}
