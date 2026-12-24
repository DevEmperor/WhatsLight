import QtQuick
import Homilia

// The message somebody answers to, inside the bubble of the answer
Item {
    id: quote

    required property MessageData message
    property real maximumWidth: 300
    readonly property real naturalWidth: Math.min(maximumWidth, Math.max(name.implicitWidth, body.implicitWidth) + 24)

    implicitHeight: Math.max(42, 4 + 22 + body.height + 8)

    Rectangle {
        anchors.fill: parent
        radius: 6
        color: Theme.bubbleOverlay
    }
    Rectangle {
        width: 4
        height: parent.height
        topLeftRadius: 6
        bottomLeftRadius: 6
        color: Theme.people[quote.message.quoteColor]
    }
    Text {
        id: name
        x: 12
        y: 4
        width: Math.min(implicitWidth, parent.width - 24)
        height: 22
        verticalAlignment: Text.AlignVCenter
        text: quote.message.quoteAuthor
        textFormat: Text.PlainText
        elide: Text.ElideRight
        color: Theme.people[quote.message.quoteColor]
        font { pointSize: Theme.authorSize; weight: Font.Medium }
        renderType: Text.NativeRendering
    }
    Text {
        id: body
        x: 12
        y: 26
        width: quote.maximumWidth - 24
        text: quote.message.quoteText
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        elide: Text.ElideRight
        maximumLineCount: 3
        lineHeightMode: Text.FixedHeight
        lineHeight: 20
        color: Theme.contentDim
        font.pointSize: Theme.quoteSize
        renderType: Text.NativeRendering
    }
}
