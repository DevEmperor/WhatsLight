import QtQuick
import WhatsLight

// The green round button at the bottom of a page. Notices come up above it, not over it
IconButton {
    id: button

    readonly property bool there: visible
    property bool counted: false

    function count(there) {
        if (counted === there)
            return
        counted = there
        Ui.pageButtons += there ? 1 : -1
    }

    anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 18 }
    width: 48
    height: 48
    fill: Theme.accent
    tint: Theme.contentOnAccent
    onThereChanged: count(there)
    Component.onCompleted: count(there)
    Component.onDestruction: count(false)
}
