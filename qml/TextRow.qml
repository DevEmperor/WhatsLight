import QtQuick
import WhatsLight

Bubble {
    id: row

    readonly property var link: message.extra.link || null
    readonly property bool wide: link !== null && message.thumbnail.length > 0
    readonly property real cardHeight: card.visible && card.item ? card.item.implicitHeight + 6 : 0
    readonly property int moreHeight: message.folded ? 22 : 0
    // Something else than text that waits to be sent
    readonly property string symbol: message.extra.held && message.extra.held.symbol || ""

    grows: true
    pictureCorner: wide
    boxCorner: link !== null
    headGap: link !== null ? 7 : 0
    paddingLeft: symbol ? 34 : 9
    contentWidth: link ? Math.max(body.implicitWidth, Math.min(maximumContentWidth, wide ? 330 : 300)) : body.implicitWidth
    contentHeight: cardHeight + body.implicitHeight + moreHeight

    Lazy {
        id: card
        x: -5
        y: -2
        width: parent.width + 8
        wanted: row.link !== null
        sourceComponent: LinkCard {
            link: row.link || ({})
            thumbnail: row.message.thumbnail
        }
    }
    Lazy {
        x: -25
        wanted: row.symbol !== ""
        sourceComponent: Icon { iconName: row.symbol; size: 19; color: Theme.contentDim }
    }
    BodyText {
        id: body
        y: row.cardHeight
        width: parent.width
        height: implicitHeight
        message: row.message
        maximumWidth: row.maximumContentWidth
        metaWidth: row.message.folded ? 0 : row.metaWidth
    }
    Lazy {
        y: body.y + body.height
        wanted: row.message.folded
        sourceComponent: Label {
            height: 20
            text: qsTr("Read more")
            size: 14.2
            color: Theme.chatLink
            Accessible.role: Accessible.Button
            Accessible.name: text
            Accessible.onPressAction: Core.send({ do: "unfold", message: row.message.messageId })
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: Core.send({ do: "unfold", message: row.message.messageId }) }
        }
    }
}
