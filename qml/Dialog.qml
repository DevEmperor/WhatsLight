import QtQuick
import QtQuick.Controls.Basic
import WhatsLight

// Ground of every dialog: title, content that scrolls if the window is too low, and buttons at the bottom right
Popup {
    id: dialog

    property string title
    property string text
    property string confirm
    property string cancel: qsTr("Cancel")
    property bool danger: false
    property bool ready: true
    property int wide: 480
    property int margin: 24
    property int level: 0
    default property alias body: slot.data
    signal confirmed()
    signal cancelled() // only by its button, not by Escape or a click beside it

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
    padding: 0
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    Overlay.modal: Rectangle { color: Theme.shade; Behavior on opacity { NumberAnimation { duration: Theme.time(120) } } }
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: Theme.time(120) }
        NumberAnimation { property: "scale"; from: 0.94; to: 1; duration: Theme.time(140); easing.type: Easing.OutCubic }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; to: 0; duration: Theme.time(90) }
        NumberAnimation { property: "scale"; to: 0.97; duration: Theme.time(90) }
    }
    background: Card { radius: 24 }
    onVisibleChanged: { Ui.covers += visible ? 1 : -1; level = Ui.covers }
    onClosed: destroy(200)
    // Without a field that takes the keys, Enter answers the question
    onOpened: if (contentItem.Window.activeFocusItem === contentItem.parent) contentItem.forceActiveFocus()

    // So high can a list be with so much beside it, before the dialog itself has to scroll
    function fitting(wanted, others) { return Math.max(200, Math.min(wanted, scroll.room - (others || 0))) }

    contentItem: Item {
        implicitHeight: column.implicitHeight + 2 * dialog.margin
        // A menu above the dialog keeps the clicks, see Main.qml
        enabled: Ui.covers <= dialog.level
        Accessible.role: Accessible.Dialog
        Accessible.name: dialog.title
        Accessible.description: dialog.text
        Keys.onReturnPressed: dialog.accept()

        Column {
            id: column
            x: dialog.margin
            y: dialog.margin
            width: parent.width - 2 * dialog.margin
            spacing: 16

            Label { id: heading; width: parent.width; visible: text; text: dialog.title; size: 19; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Label { id: words; width: parent.width; visible: text; text: dialog.text; size: 14.5; dim: true; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Flickable {
                id: scroll
                readonly property real room: (dialog.parent ? dialog.parent.height : 800) - 40 - 2 * dialog.margin
                                             - (heading.visible ? heading.height + 16 : 0) - (words.visible ? words.height + 16 : 0) - (buttons.visible ? buttons.height + 16 : 0)
                x: -dialog.margin
                width: parent.width + 2 * dialog.margin
                height: Math.min(slot.implicitHeight, room)
                visible: slot.children.length > 0
                contentHeight: slot.implicitHeight
                interactive: contentHeight > height
                clip: interactive
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.vertical: ThinScrollBar {}
                SmoothScroll { target: scroll }
                Column { id: slot; x: dialog.margin; width: parent.width - 2 * dialog.margin; spacing: 6 }
            }
            Row {
                id: buttons
                anchors.right: parent.right
                topPadding: 4
                spacing: 10
                visible: dialog.confirm || dialog.cancel
                PushButton { visible: dialog.cancel; outlined: true; text: dialog.cancel; onClicked: { dialog.cancelled(); dialog.close() } }
                PushButton { visible: dialog.confirm; danger: dialog.danger; enabled: dialog.ready; text: dialog.confirm; onClicked: dialog.accept() }
            }
        }
    }
}
