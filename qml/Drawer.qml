import QtQuick
import WhatsLight

// The right column: details, search in the chat, message info or the votes of a poll. It slides in and out within its place.
Item {
    id: drawer

    property real shown: Ui.drawer ? 1 : 0
    Behavior on shown { NumberAnimation { duration: Theme.time(150); easing.type: Easing.OutCubic } }
    // Stays until it is out of sight
    property string page
    readonly property string wanted: Ui.drawer
    onWantedChanged: if (wanted) page = wanted
    onShownChanged: if (!shown) page = ""
    Component.onCompleted: page = wanted

    clip: shown < 1
    visible: shown > 0 && !Ui.pageCovers

    Rectangle {
        x: Math.round(drawer.width * (1 - drawer.shown))
        width: parent.width
        height: parent.height
        color: Theme.surface

        Divider { height: parent.height; z: 5 }
        Loader {
            id: slot
            anchors { fill: parent; leftMargin: 1 }
            enabled: Ui.drawer !== ""
            sourceComponent: drawer.page === "info" ? info : drawer.page === "search" ? search : drawer.page === "receipts" ? receipts : drawer.page === "votes" ? votes : null
            onLoaded: if (drawer.shown === 1) entrance.restart()
        }
        Entrance { id: entrance; item: slot }
    }
    Component { id: info; InfoDrawer {} }
    Component { id: search; SearchDrawer {} }
    Component { id: receipts; ReceiptsDrawer {} }
    Component { id: votes; VotesDrawer {} }
}
