import QtQuick
import WhatsLight

// A description with working links. A long one shows its first lines until somebody wants to read on.
Column {
    id: root

    property string text
    property int lines: 5
    property alias size: words.size
    property bool open: false
    readonly property bool longer: words.lineCount > lines

    onTextChanged: open = false

    // Cut off instead of shortened: Qt crashes when a screen reader asks for a link in the lines a text leaves out
    Item {
        width: parent.width
        height: (root.open ? words.lineCount : Math.min(words.lineCount, root.lines)) * words.lineHeight
        clip: root.longer && !root.open
        Label {
            id: words
            width: parent.width
            textFormat: Text.StyledText
            text: Ui.linked(root.text)
            size: 14.5
            wrapMode: Text.Wrap
            elide: Text.ElideNone
            lineHeightMode: Text.FixedHeight
            lineHeight: Math.round(size * 1.38)
            linkColor: Theme.link
            onLinkActivated: link => Ui.openLink(link, words, 0, words.height)
            Accessible.role: Accessible.StaticText
            Accessible.name: root.text
            HoverHandler { cursorShape: words.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor }
        }
    }
    Label {
        visible: root.longer
        topPadding: 4
        text: root.open ? qsTr("Read less") : qsTr("Read more")
        size: root.size
        color: Theme.link
        Accessible.role: Accessible.Button
        Accessible.name: text
        Accessible.onPressAction: root.open = !root.open
        HoverHandler { cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.open = !root.open }
    }
}
