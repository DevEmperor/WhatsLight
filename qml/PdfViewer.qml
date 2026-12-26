import QtQuick
import WhatsLight

// Reads a PDF over the whole window, without another program
Rectangle {
    id: viewer

    property string message
    property string title
    property real zoom: 1
    readonly property int number: Math.max(0, pages.indexAt(pages.width / 2, pages.contentY + pages.height / 3)) + 1

    function show(data) {
        message = data.message
        title = data.name
        zoom = 1
        paper.path = data.path
        visible = true
        forceActiveFocus()
        pages.positionViewAtBeginning()
    }
    function close() {
        visible = false
        paper.path = ""
    }
    function outside() {
        Core.send({ do: "open", message: message, outside: true })
        close()
    }
    function zoomTo(next) {
        // The page in sight stays in sight
        const at = number - 1
        zoom = Math.max(0.5, Math.min(3, next))
        pages.positionViewAtIndex(at, ListView.Beginning)
    }
    function scroll(by) {
        const lowest = pages.originY + Math.max(0, pages.contentHeight - pages.height)
        pages.contentY = Math.max(pages.originY, Math.min(lowest, pages.contentY + by))
    }

    visible: false
    focus: visible
    color: Theme.dark ? "#0b0c0c" : "#e9ebec"
    Keys.onPressed: event => {
        switch (event.key) {
        case Qt.Key_Escape: close(); break
        case Qt.Key_Plus: zoomTo(zoom * 1.25); break
        case Qt.Key_Minus: zoomTo(zoom / 1.25); break
        case Qt.Key_0: zoomTo(1); break
        case Qt.Key_Down: scroll(80); break
        case Qt.Key_Up: scroll(-80); break
        case Qt.Key_Space:
        case Qt.Key_PageDown: scroll(pages.height * 0.9); break
        case Qt.Key_PageUp: scroll(-pages.height * 0.9); break
        case Qt.Key_Home: pages.positionViewAtBeginning(); break
        case Qt.Key_End: pages.positionViewAtEnd(); break
        default: return
        }
        event.accepted = true
    }
    // Nothing below gets a click
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons }

    Paper { id: paper }

    Rectangle {
        id: bar
        width: parent.width
        height: 66
        color: Theme.surface
        Column {
            x: 24
            width: tools.x - x - 12
            anchors.verticalCenter: parent.verticalCenter
            Label { width: parent.width; text: viewer.title; size: 16; strong: true; elide: Text.ElideMiddle }
            Label {
                width: parent.width
                visible: paper.sheets.length > 0
                text: qsTr("Page %1 of %2").arg(viewer.number).arg(paper.sheets.length)
                size: 13
                dim: true
            }
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
            spacing: 6
            IconButton { iconName: "zoom-out"; hint: qsTr("Zoom out"); enabled: viewer.zoom > 0.5; onClicked: viewer.zoomTo(viewer.zoom / 1.25) }
            IconButton { iconName: "zoom-in"; hint: qsTr("Zoom in"); enabled: viewer.zoom < 3; onClicked: viewer.zoomTo(viewer.zoom * 1.25) }
            IconButton { iconName: "open-in-new"; hint: qsTr("Open with another app"); onClicked: viewer.outside() }
            IconButton { iconName: "forwarded"; hint: qsTr("Forward"); onClicked: { const message = viewer.message; viewer.close(); Ui.dialog("forward", { messages: [message] }) } }
            IconButton { iconName: "download"; hint: qsTr("Save as…"); onClicked: Core.send({ do: "save_as", message: viewer.message }) }
            IconButton { iconName: "close"; hint: qsTr("Close"); onClicked: viewer.close() }
        }
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.divider }
    }

    SmoothList {
        id: pages
        anchors { top: bar.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        readonly property real wide: Math.min(width - 60, 860) * viewer.zoom
        contentWidth: Math.max(width, wide + 60)
        flickableDirection: Flickable.AutoFlickIfNeeded
        cacheBuffer: 1200
        topMargin: 16
        bottomMargin: 16
        spacing: 14
        model: paper.sheets
        delegate: Item {
            id: page
            required property size modelData
            required property int index
            width: pages.contentWidth
            height: pages.wide * modelData.height / modelData.width
            Accessible.role: Accessible.Graphic
            Accessible.name: qsTr("Page %1").arg(index + 1)
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: pages.wide
                height: parent.height
                color: "#ffffff"
                border { width: 1; color: Theme.dark ? "transparent" : "#d5d9db" }
                Label { anchors.centerIn: parent; visible: sheet.status !== Image.Ready; text: page.index + 1; size: 28; color: "#c6cacc" }
                Image {
                    id: sheet
                    anchors { fill: parent; margins: 1 }
                    source: Pictures.sheet(paper.path, page.index + 1)
                    sourceSize.width: Math.round(pages.wide * Screen.devicePixelRatio)
                    asynchronous: true
                    retainWhileLoading: true
                    cache: false
                }
            }
        }
    }
    Column {
        anchors.centerIn: pages
        visible: viewer.visible && paper.failed
        width: Math.min(360, parent.width - 60)
        spacing: 16
        Paragraph { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: qsTr("This PDF can't be shown here. It may be damaged or need a password."); size: 15 }
        PushButton { anchors.horizontalCenter: parent.horizontalCenter; text: qsTr("Open with another app"); onClicked: viewer.outside() }
    }
}
