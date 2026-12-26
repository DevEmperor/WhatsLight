import QtQuick
import WhatsLight

// Several pictures sent together: up to four tiles, the last one counts the rest
Bubble {
    id: row

    readonly property var items: message.extra.items || []
    readonly property bool hasCaption: message.text.length > 0
    readonly property int edge: Math.min(maximumContentWidth, 330)
    readonly property int tile: (edge - 3) / 2
    readonly property int shown: Math.min(items.length, 4)
    readonly property int gridHeight: shown > 2 ? 2 * tile + 3 : tile

    paddingTop: 3
    paddingRight: 3
    paddingBottom: hasCaption ? 8 : 3
    paddingLeft: 3
    metaBottom: hasCaption ? 3 : 6
    lightMeta: !hasCaption
    contentWidth: edge
    contentHeight: gridHeight + (hasCaption ? 7 + caption.implicitHeight - 3 : 0)

    Repeater {
        model: row.shown
        RoundedImage {
            id: tile
            required property int index
            readonly property var item: row.items[index] || ({})
            readonly property var file: item.file || ({})
            readonly property bool here: !!file.path

            x: index % 2 * (row.tile + 3)
            y: Math.floor(index / 2) * (row.tile + 3)
            width: index === 2 && row.shown === 3 ? row.edge : row.tile
            height: row.tile
            path: file.path || ""
            film: !!item.video
            preview: item.thumbnail || ""
            shade: !row.hasCaption && index >= row.shown - (row.shown > 2 ? 2 : 1)

            Accessible.role: Accessible.Button
            Accessible.name: (item.video ? qsTr("Open video %1 of %2") : qsTr("Open photo %1 of %2")).arg(index + 1).arg(row.items.length)
            Accessible.onPressAction: if (here) Ui.viewerRequested(item.id)
            Component.onCompleted: if (!here && item.id) Core.send({ do: "want", message: item.id })

            Rectangle {
                anchors.fill: parent
                radius: 6
                visible: tile.index === 3 && row.items.length > 4
                color: Qt.rgba(0, 0, 0, 0.45)
                Label { anchors.centerIn: parent; text: "+" + (row.items.length - 3); size: 30; color: "white" }
            }
            TransferButton {
                anchors.centerIn: parent
                visible: (!here || play) && !(tile.index === 3 && row.items.length > 4)
                here: tile.here
                play: !!tile.item.video
                state_: tile.file.state || ""
                percent: tile.file.percent === undefined ? -1 : tile.file.percent
                onDownload: Core.send({ do: "download", message: tile.item.id })
                onActivated: Ui.viewerRequested(tile.item.id)
            }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: if (tile.here) Ui.viewerRequested(tile.item.id) }
        }
    }
    BodyText {
        id: caption
        x: 6
        y: row.gridHeight + 7
        width: parent.width - 10
        height: implicitHeight
        visible: row.hasCaption
        message: row.message
        maximumWidth: row.edge - 10
        metaWidth: row.metaWidth
    }
}
