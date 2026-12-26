import QtQuick
import WhatsLight

// Text of a message or caption with working links
MessageText {
    id: body

    font.pointSize: Theme.textSize
    lineHeight: Theme.textLineHeight
    color: Theme.content
    linkColor: Theme.chatLink
    selectionColor: Theme.selection
    onLinkActivated: (link, at) => Ui.openLink(link, body, at.x, at.y + 6)
}
