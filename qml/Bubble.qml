import QtQuick
import Homilia

// Everything the bubbles have in common: place, tail, author, forwarded label, quote, time and reactions.
// Kinds of messages put their content inside and say how large it is.
// All sizes are bound directly instead of using Column or Row, since those only settle a frame later.
Item {
    id: row

    required property MessageData message
    // Size of the content, without the padding of the bubble
    property real contentWidth: 0
    property real contentHeight: 0
    property int paddingTop: 6
    property int paddingRight: 7
    property int paddingBottom: 8
    property int paddingLeft: 9
    property int metaBottom: 3
    property int metaRight: 7
    property bool background: true
    property bool lightMeta: false // white time on a picture

    default property alias content: contentItem.data
    readonly property alias bubble: bubble
    readonly property real metaWidth: meta.width
    readonly property int side: 63
    readonly property real maximumBubbleWidth: Math.floor((width - 2 * side) * 0.65)
    readonly property real maximumContentWidth: maximumBubbleWidth - paddingLeft - paddingRight
    readonly property bool hasQuote: message.quoteText.length > 0

    implicitHeight: bubble.height + (message.reactionCount ? 22 : 0) + (message.lastInGroup ? 12 : 2)

    Item {
        id: bubble

        // Parts above the content, from top to bottom
        readonly property real authorBottom: author.visible ? row.paddingTop + author.height : row.paddingTop
        readonly property real forwardedBottom: authorBottom + (forwarded.visible ? 20 : 0)
        readonly property real quoteTop: author.visible || forwarded.visible ? forwardedBottom + 3 : 4
        readonly property real contentTop: quote.visible ? quoteTop + quote.height + 6 : forwardedBottom

        x: row.message.outgoing ? row.width - row.side - width : row.side
        width: Math.min(row.maximumBubbleWidth,
                        Math.max(row.contentWidth + row.paddingLeft + row.paddingRight,
                                 author.visible ? author.implicitWidth + 18 : 0,
                                 forwarded.visible ? 118 : 0,
                                 quote.visible && quote.item ? quote.item.naturalWidth + 8 : 0))
        height: contentTop + row.contentHeight + row.paddingBottom

        Rectangle {
            y: 1
            width: parent.width
            height: parent.height
            radius: Theme.bubbleRadius
            color: Theme.bubbleShadow
            visible: row.background
        }

        Icon {
            iconName: "tail"
            size: 13
            sourceSize: Qt.size(8, 13)
            mirror: row.message.outgoing
            x: row.message.outgoing ? parent.width : -8
            color: surface.color
            visible: row.background && row.message.firstInGroup
        }

        Rectangle {
            id: surface
            anchors.fill: parent
            radius: Theme.bubbleRadius
            topLeftRadius: row.message.firstInGroup && !row.message.outgoing ? 0 : radius
            topRightRadius: row.message.firstInGroup && row.message.outgoing ? 0 : radius
            color: row.message.outgoing ? Theme.bubbleOutgoing : Theme.bubbleIncoming
            visible: row.background
        }

        Text {
            id: author
            x: 9
            y: row.paddingTop - 1
            width: Math.min(implicitWidth, parent.width - 18)
            height: 22
            visible: row.message.showAuthor
            text: row.message.author
            textFormat: Text.PlainText
            elide: Text.ElideRight
            verticalAlignment: Text.AlignVCenter
            color: Theme.people[row.message.authorColor]
            font { pointSize: Theme.authorSize; weight: Font.Medium }
            renderType: Text.NativeRendering
        }

        Lazy {
            id: forwarded
            x: 9
            y: bubble.authorBottom
            wanted: row.message.forwarded
            sourceComponent: Item {
                implicitHeight: 20
                Icon { id: arrow; iconName: "forwarded"; size: 16; y: 1 }
                Text {
                    x: 20
                    text: qsTr("Forwarded")
                    color: Theme.contentDim
                    font { pointSize: Theme.smallSize; italic: true }
                    renderType: Text.NativeRendering
                }
            }
        }

        Lazy {
            id: quote
            x: 4
            y: bubble.quoteTop
            width: parent.width - 8
            wanted: row.hasQuote
            sourceComponent: Quote { message: row.message; maximumWidth: row.maximumBubbleWidth - 8 }
        }

        Item {
            id: contentItem
            x: row.paddingLeft
            y: bubble.contentTop
            width: parent.width - row.paddingLeft - row.paddingRight
            height: row.contentHeight
        }

        Item {
            id: meta

            readonly property color tint: row.lightMeta ? "white" : Theme.contentDim

            x: parent.width - width - row.metaRight
            y: parent.height - row.metaBottom - 15
            width: 4 + (star.visible ? 15 : 0) + (edited.visible ? edited.implicitWidth + 4 : 0) + time.implicitWidth
                   + (ticks.visible ? 19 : 0)
            height: 15

            Icon {
                id: star
                x: 4
                y: 2
                iconName: "star-filled"
                size: 11
                color: meta.tint
                visible: row.message.starred
            }
            Text {
                id: edited
                x: 4 + (star.visible ? 15 : 0)
                visible: row.message.edited
                text: qsTr("Edited")
                color: meta.tint
                font: time.font
                renderType: Text.NativeRendering
            }
            Text {
                id: time
                x: parent.width - implicitWidth - (ticks.visible ? 19 : 0)
                text: row.message.time
                textFormat: Text.PlainText
                color: meta.tint
                font.pointSize: Theme.metaSize
                renderType: Text.NativeRendering
            }
            Icon {
                id: ticks
                x: parent.width - 16
                y: 2
                sourceSize: Qt.size(16, 11)
                iconName: row.message.status === MessageStatus.Pending ? "tick-pending"
                          : row.message.status === MessageStatus.Sent ? "tick-single" : "tick-double"
                color: row.message.status === MessageStatus.Read ? Theme.read : meta.tint
                visible: row.message.outgoing
            }
        }
    }

    Lazy {
        x: row.side - 38
        wanted: row.message.showAuthor
        sourceComponent: Image {
            width: 28
            height: 28
            sourceSize: Qt.size(28 * Screen.devicePixelRatio, 28 * Screen.devicePixelRatio)
            source: row.message.avatar ? "image://demo/" + row.message.avatar : ""
            asynchronous: true
        }
    }

    Lazy {
        id: reactions
        // Reactions overlap the lower edge of the bubble
        x: row.message.outgoing ? bubble.x + bubble.width - width - 8 : bubble.x + 8
        y: bubble.height - 4
        wanted: row.message.reactionCount > 0
        sourceComponent: Rectangle {
            implicitWidth: emoji.implicitWidth + (number.visible ? number.implicitWidth + 4 : 0) + 12
            implicitHeight: 24
            radius: 12
            color: Theme.bubbleIncoming
            border { width: 1; color: Theme.wallpaper }
            Text {
                id: emoji
                x: 6
                anchors.verticalCenter: parent.verticalCenter
                text: row.message.reactions
                color: "black" // a transparent colour would also fade the emoji
                font.pointSize: Theme.points(15)
                renderType: Text.NativeRendering
            }
            Text {
                id: number
                anchors { right: parent.right; rightMargin: 7; verticalCenter: parent.verticalCenter }
                visible: row.message.reactionCount > 1
                text: row.message.reactionCount
                color: Theme.contentDim
                font.pointSize: Theme.points(12)
                renderType: Text.NativeRendering
            }
        }
    }
}
