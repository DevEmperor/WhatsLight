import QtQuick
import WhatsLight

// The right column: details, search in the chat or message info
Rectangle {
    id: drawer

    color: Theme.surface

    Rectangle { width: 1; height: parent.height; color: Theme.divider; z: 5 }
    Loader {
        anchors { fill: parent; leftMargin: 1 }
        sourceComponent: Ui.drawer === "info" ? info : Ui.drawer === "search" ? search : Ui.drawer === "receipts" ? receipts : null
    }
    Component { id: info; InfoDrawer {} }
    Component { id: search; SearchDrawer {} }
    Component { id: receipts; ReceiptsDrawer {} }
}
