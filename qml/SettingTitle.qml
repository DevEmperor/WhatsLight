import QtQuick
import WhatsLight

// Heads a group of settings. A line parts it from the one above.
Label {
    id: title

    property bool line: y > 1

    x: 26
    width: parent ? parent.width - 52 : implicitWidth
    topPadding: line ? 26 : 10
    bottomPadding: 6
    size: 14
    strong: true
    dim: true
    Accessible.role: Accessible.Heading
    Accessible.name: text

    Divider { x: -title.x; y: 9; width: title.width + 52; visible: title.line }
}
