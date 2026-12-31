import QtQuick
import WhatsLight

// Title and picture of a linked page
Item {
    id: card

    property var link: ({})
    property string thumbnail

    implicitHeight: picture.height + words.implicitHeight + 16
    Accessible.role: Accessible.Link
    Accessible.name: link.title || link.host || ""
    Accessible.description: link.text || ""
    Accessible.onPressAction: Core.send({ do: "open_link", link: link.url })

    Rectangle {
        anchors.fill: parent
        radius: 6
        color: Theme.bubbleOverlay
    }
    Image {
        id: picture
        width: parent.width
        height: card.thumbnail ? 150 : 0
        visible: card.thumbnail
        property real sharpness: Screen.devicePixelRatio
        source: Pictures.preview(card.thumbnail, Math.round(6 * sharpness), Pictures.Top)
        sourceSize: Qt.size(Math.round(width * sharpness), Math.round(150 * sharpness))
        asynchronous: true
    }
    Column {
        id: words
        x: 10
        y: picture.height + 8
        width: parent.width - 20
        spacing: 2
        Label { width: parent.width; visible: text; text: card.link.title || ""; size: 14; strong: true; wrapMode: Text.Wrap; maximumLineCount: 2 }
        Label { width: parent.width; visible: text; text: card.link.text || ""; size: 12.5; dim: true; wrapMode: Text.Wrap; maximumLineCount: 2 }
        Label { width: parent.width; text: card.link.host || ""; size: 12; dim: true }
    }
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: Core.send({ do: "open_link", link: card.link.url }) }
}
