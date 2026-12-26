import QtQuick
import WhatsLight

// Deleted messages, and those that only open on the phone or are of an unknown kind
Bubble {
    id: row

    contentWidth: Math.min(maximumContentWidth, text.implicitWidth + 26 + metaWidth)
    contentHeight: text.implicitHeight

    Icon {
        y: -1
        iconName: row.message.kind === MessageKind.Deleted ? "deleted"
                  : row.message.kind === MessageKind.Phone ? (row.message.extra.once ? "view-once" : "phone") : "help"
        size: 18
    }
    Label {
        id: text
        x: 24
        width: Math.min(implicitWidth, row.maximumContentWidth - 26 - row.metaWidth)
        text: row.message.text
        size: 14.2
        dim: true
        font.italic: true
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        lineHeightMode: Text.FixedHeight
        lineHeight: 20
    }
}
