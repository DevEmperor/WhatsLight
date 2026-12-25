import QtQuick
import WhatsLight

// Plain text with its size in pixels
Text {
    property real size: 14
    property bool strong: false
    property bool dim: false

    textFormat: Text.PlainText
    elide: Text.ElideRight
    color: dim ? Theme.contentDimSolid : Theme.content
    font { pointSize: Theme.points(size); weight: strong ? Font.Medium : Font.Normal }
    renderType: Text.NativeRendering
}
