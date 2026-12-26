import QtQuick
import QtQuick.Controls.Basic as Controls
import WhatsLight

// A pack of stickers somebody shared
Dialog {
    id: dialog

    property var given: ({}) // {name, publisher, dir, stickers, known}

    title: given.name || qsTr("Sticker pack")
    text: given.publisher || ""
    wide: 480
    cancel: qsTr("Close")
    confirm: given.known ? "" : qsTr("Add to my stickers")
    onConfirmed: Core.send({ do: "add_pack", dir: given.dir, name: given.name })

    GridView {
        id: grid
        width: parent.width
        height: Math.min(380, contentHeight)
        cellWidth: Math.floor(width / 4)
        cellHeight: cellWidth
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: dialog.given.stickers || []
        Controls.ScrollBar.vertical: ThinScrollBar {}
        SmoothScroll { target: grid }
        delegate: Item {
            id: cell
            required property string modelData
            width: grid.cellWidth
            height: grid.cellHeight
            AnimatedPicture { anchors { fill: parent; margins: 8 } path: cell.modelData; playing: hover.hovered }
            HoverHandler { id: hover }
        }
    }
    Label { width: parent.width; visible: !!dialog.given.known; text: qsTr("This pack is among your stickers"); size: 14; dim: true; topPadding: 12 }
}
