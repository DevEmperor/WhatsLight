import QtQuick
import Homilia

Bubble {
    id: row

    contentWidth: body.implicitWidth
    contentHeight: body.implicitHeight

    MessageText {
        id: body
        anchors.fill: parent
        message: row.message
        font.pointSize: Theme.textSize
        lineHeight: Theme.textLineHeight
        maximumWidth: row.maximumContentWidth
        metaWidth: row.metaWidth
        color: Theme.content
        linkColor: Theme.link
    }
}
