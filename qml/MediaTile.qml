import QtQuick
import WhatsLight

// Small square picture in the details of a chat
Item {
    id: tile

    required property var item
    property bool choosing: false
    property bool checked: false
    signal toggled()
    signal menuWanted(real x, real y, var from)

    Accessible.role: choosing ? Accessible.CheckBox : Accessible.Button
    Accessible.name: item.video ? qsTr("Video") : qsTr("Photo")
    Accessible.checkable: choosing
    Accessible.checked: checked
    Accessible.onPressAction: choosing ? toggled() : Ui.viewerRequested(item.message)

    // The picture of a video comes without the whole file
    Component.onCompleted: if (item.video && !item.path) Core.send({ do: "want", message: item.message })

    // Scaled instead of resized, so the picture is not loaded again
    RoundedImage { anchors.fill: parent; scale: tile.checked ? 0.9 : 1; path: tile.item.path || ""; film: !!tile.item.video; preview: tile.item.thumbnail || ""; radius: 8; shade: !!tile.item.video }
    Row {
        anchors { left: parent.left; bottom: parent.bottom; margins: tile.checked ? 11 : 5 }
        visible: !!tile.item.video
        spacing: 3
        Icon { iconName: "video-filled"; size: 14; color: "white" }
        Label { text: Ui.clock(tile.item.seconds || 0); size: 11.5; color: "white" }
    }
    Rectangle {
        anchors { right: parent.right; top: parent.top; margins: 5 }
        visible: tile.choosing
        width: 24
        height: 24
        radius: 12
        color: tile.checked ? Theme.accent : Qt.rgba(0, 0, 0, 0.35)
        border { width: tile.checked ? 0 : 2; color: "white" }
        Icon { anchors.centerIn: parent; visible: tile.checked; iconName: "check"; size: 16; color: Theme.contentOnAccent }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: tile.choosing ? tile.toggled() : Ui.viewerRequested(tile.item.message) }
    TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => tile.menuWanted(point.position.x, point.position.y, tile) }
}
