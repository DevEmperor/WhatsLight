import QtQuick
import WhatsLight

// A word in a bubble that does something
Label {
    id: link

    signal activated

    color: Theme.chatLink
    elide: Text.ElideNone
    font.underline: hover.hovered
    Accessible.role: Accessible.Button
    Accessible.name: text
    Accessible.onPressAction: activated()
    HoverHandler { id: hover; enabled: !Ui.selecting; margin: 3; cursorShape: Qt.PointingHandCursor }
    TapHandler { enabled: !Ui.selecting; margin: 3; onTapped: link.activated() }
}
