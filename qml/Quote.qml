import QtQuick
import WhatsLight

// The message somebody answers to, inside the bubble of the answer
Item {
    id: quote

    required property MessageData message
    property real maximumWidth: 300
    readonly property bool pictured: message.quoteThumbnail.length > 0
    readonly property int symbolWidth: message.quoteSymbol ? 20 : 0
    readonly property real naturalWidth: Math.min(maximumWidth, Math.max(name.implicitWidth, body.implicitWidth + symbolWidth) + 24 + (pictured ? 58 : 0))

    implicitHeight: Math.max(pictured ? 58 : 42, 4 + 22 + body.height + 8)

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
        color: Theme.person(quote.message.quoteColor)
    }
    Text {
        id: name
        x: 12
        y: 4
        width: Math.min(implicitWidth, parent.width - 24 - (quote.pictured ? 58 : 0))
        height: 22
        verticalAlignment: Text.AlignVCenter
        text: quote.message.quoteAuthor
        textFormat: Text.PlainText
        elide: Text.ElideRight
        color: Theme.person(quote.message.quoteColor)
        font { pointSize: Theme.authorSize; weight: Font.Medium }
        renderType: Text.NativeRendering
    }
    Icon {
        x: 11
        y: 27
        visible: quote.symbolWidth > 0
        iconName: visible ? symbols[quote.message.quoteSymbol] || "" : ""
        size: 17
        readonly property var symbols: ({
            photo: "camera-filled", video: "video-filled", gif: "gif", mic: "mic-filled", headphones: "headphones",
            document: "document-filled", sticker: "sticker", location: "location-filled", person: "person-filled",
            poll: "poll-filled", deleted: "deleted", "view-once": "view-once", phone: "phone", timer: "timer",
            call: "call-filled", videocall: "video-filled"
        })
    }
    Text {
        id: body
        x: 12 + quote.symbolWidth
        y: 26
        width: quote.maximumWidth - 24 - quote.symbolWidth - (quote.pictured ? 58 : 0)
        text: quote.message.quoteText
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        elide: Text.ElideRight
        maximumLineCount: 3
        lineHeightMode: Text.FixedHeight
        lineHeight: 20
        color: Theme.contentDimSolid
        font.pointSize: Theme.quoteSize
        renderType: Text.NativeRendering
    }
    Image {
        anchors { right: parent.right; top: parent.top; bottom: parent.bottom }
        width: 58
        visible: quote.pictured
        source: Pictures.preview(quote.message.quoteThumbnail)
        sourceSize: Qt.size(58 * Screen.devicePixelRatio, 58 * Screen.devicePixelRatio)
        fillMode: Image.PreserveAspectCrop
        clip: true
        asynchronous: true
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: quote.go() }
    Accessible.role: Accessible.Button
    Accessible.name: qsTr("Reply to %1: %2").arg(message.quoteAuthor).arg(message.quoteText)
    Accessible.onPressAction: go()

    function go() {
        if (message.quoteChat)
            Ui.openChat(message.quoteChat, message.quoteId)
        else
            Core.send({ do: "go_to", message: message.quoteId })
    }
}
