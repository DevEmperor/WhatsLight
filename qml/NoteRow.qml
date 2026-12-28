import QtQuick
import WhatsLight

// Deleted messages, and those that only open on the phone or are of an unknown kind
Bubble {
    id: row

    // It was here before it was deleted, so it can be shown. In a narrow window that stands below, beside the time
    readonly property int showRoom: show.visible ? show.implicitWidth + 10 : 0
    readonly property bool below: show.visible && text.implicitWidth + 26 + showRoom + metaWidth > maximumContentWidth

    grows: true
    headGap: 0
    contentWidth: Math.min(maximumContentWidth, text.implicitWidth + 26 + (below ? 0 : showRoom + metaWidth))
    contentHeight: text.implicitHeight + (below ? 20 : 0)

    Icon {
        y: -1
        iconName: row.message.kind === MessageKind.Deleted ? "deleted"
                  : row.message.kind === MessageKind.Phone ? (row.message.extra.once ? "view-once" : "phone") : "help"
        size: 18
    }
    Label {
        id: text
        x: 24
        width: Math.min(implicitWidth, row.maximumContentWidth - 26 - (row.below ? 0 : row.showRoom + row.metaWidth))
        text: row.message.text
        size: 14.2
        dim: true
        font.italic: true
        wrapMode: Text.Wrap
        elide: Text.ElideNone
        lineHeightMode: Text.FixedHeight
        lineHeight: 20
    }
    BubbleLink {
        id: show
        x: row.below ? text.x : text.x + text.width + 10
        y: row.below ? text.implicitHeight : 0
        height: 20
        verticalAlignment: Text.AlignVCenter
        visible: row.gone !== null && !row.gone.shown
        text: qsTr("Show")
        size: 14.2
        onActivated: Core.send({ do: "show_deleted", message: row.message.messageId, on: true })
    }
}
