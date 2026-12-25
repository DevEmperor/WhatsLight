import QtQuick
import WhatsLight

// A whole pack of stickers somebody shared
Bubble {
    id: row

    readonly property var pack: message.extra

    contentWidth: Math.min(maximumContentWidth, 270)
    contentHeight: 58

    Icon { y: 8; iconName: "sticker"; size: 40; color: Theme.accent }
    Column {
        x: 54
        y: 7
        width: parent.width - x
        Label { width: parent.width; text: row.pack.name || qsTr("Sticker pack"); size: 15; strong: true }
        Label {
            width: parent.width
            text: [row.pack.publisher, row.pack.count ? qsTr("%1 stickers").arg(row.pack.count) : ""].filter(part => part).join(" • ")
            size: 13
            dim: true
        }
    }
}
