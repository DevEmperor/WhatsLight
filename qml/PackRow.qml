import QtQuick
import WhatsLight

// A whole pack of stickers somebody shared
Bubble {
    id: row

    readonly property var pack: message.extra

    paddingTop: 10
    paddingBottom: 0
    paddingLeft: 0
    paddingRight: 0
    metaBottom: 45
    contentWidth: Math.min(maximumContentWidth, 290)
    contentHeight: 104

    Icon { x: 14; y: 6; iconName: "sticker"; size: 40; color: Theme.accent }
    Column {
        x: 68
        y: 5
        width: parent.width - x - 12
        Label { width: parent.width; text: row.pack.name || qsTr("Sticker pack"); size: 15; strong: true }
        Label {
            width: parent.width
            text: [row.pack.publisher, row.pack.count ? qsTr("%n stickers", "1 sticker", row.pack.count) : ""].filter(part => part).join(" • ")
            size: 13
            dim: true
        }
    }
    CardActions {
        y: parent.height - 39
        width: parent.width
        entries: [{ text: qsTr("View sticker pack"), run: () => Core.send({ do: "view_pack", message: row.message.messageId }) }]
    }
}
