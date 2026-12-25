import QtQuick
import WhatsLight

// Text of a message or caption with working links
MessageText {
    font.pointSize: Theme.textSize
    lineHeight: Theme.textLineHeight
    color: Theme.content
    linkColor: Theme.link
    selectionColor: Theme.selection
    onLinkActivated: link => Core.send({ do: "open_link", link: link })
}
