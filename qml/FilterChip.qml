import QtQuick
import WhatsLight

// One of several filters or kinds in a row
Rectangle {
    id: chip

    property alias text: name.text
    property bool chosen: false
    signal clicked()
    signal menuRequested(var item, real x, real y)

    width: name.implicitWidth + 24
    height: 32
    radius: 16
    color: chosen ? Theme.accentDim : hover.hovered ? Theme.surfaceHighlight : "transparent"
    border { width: chosen ? 0 : 1; color: Theme.divider }
    Accessible.role: Accessible.Button
    Accessible.name: text

    Label {
        id: name
        anchors.centerIn: parent
        size: 14
        strong: true
        color: chip.chosen ? Theme.accentEmphasized : Theme.contentDim
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { onTapped: chip.clicked() }
    TapHandler { acceptedButtons: Qt.RightButton; onTapped: point => chip.menuRequested(chip, point.position.x, point.position.y) }
}
