import QtQuick
import WhatsLight

// Photos and videos of a chat over the whole window
Rectangle {
    id: viewer

    property var items: []
    property int current: 0
    property string title
    // A single picture without a chat around it, like somebody's profile photo
    property string single
    readonly property var item: items[current] || null
    readonly property string path: single || (item ? item.path || "" : "")
    readonly property bool isVideo: !single && !!item && item.video

    function openMessage(message) { Core.send({ do: "gallery", message: message }) }
    function showGallery(data) {
        const at = data.items.findIndex(item => item.message === data.around)
        single = ""
        title = data.title
        items = data.items
        current = at < 0 ? data.items.length - 1 : at
        reset()
        visible = items.length > 0
        forceActiveFocus()
        load()
    }
    function showPicture(path, name) {
        items = []
        title = name
        single = path
        reset()
        visible = true
        forceActiveFocus()
    }
    function load() {
        if (item && !item.path)
            Core.send({ do: "download", message: item.message })
    }
    function arrived(message, file) {
        const at = items.findIndex(item => item.message === message)
        if (at < 0)
            return
        const next = items.slice()
        next[at] = Object.assign({}, next[at], { path: file })
        items = next
    }
    function step(by) {
        if (current + by < 0 || current + by >= items.length)
            return
        current += by
        reset()
        load()
    }
    function reset() { picture.zoom = 1; picture.x = 0; picture.y = 0 }
    function close() { visible = false; items = []; single = "" }

    visible: false
    focus: visible
    color: Theme.dark ? "#0b0c0c" : "#ffffff"
    Keys.onEscapePressed: close()
    Keys.onLeftPressed: step(-1)
    Keys.onRightPressed: step(1)
    Keys.onPressed: event => {
        if (event.key === Qt.Key_Plus) picture.zoomTo(picture.zoom * 1.25)
        else if (event.key === Qt.Key_Minus) picture.zoomTo(picture.zoom / 1.25)
        else return
        event.accepted = true
    }
    MouseArea { anchors.fill: parent; onClicked: viewer.close() }

    Item {
        id: stage
        anchors { top: bar.bottom; left: parent.left; right: parent.right; bottom: strip.top; leftMargin: 76; rightMargin: 76; topMargin: 8; bottomMargin: 8 }
        clip: picture.zoom > 1

        Image {
            anchors.fill: parent
            visible: !viewer.isVideo && picture.status !== Image.Ready && !viewer.single
            source: viewer.item && viewer.item.thumbnail ? Pictures.preview(viewer.item.thumbnail) : ""
            fillMode: Image.PreserveAspectFit
        }
        Image {
            id: picture
            property real zoom: 1
            function zoomTo(next) {
                zoom = Math.max(1, Math.min(6, next))
                if (zoom === 1) { x = 0; y = 0 }
            }
            width: parent.width
            height: parent.height
            visible: !viewer.isVideo
            scale: zoom
            source: viewer.isVideo ? "" : Pictures.whole(viewer.path)
            sourceSize: Qt.size(Math.max(1, stage.width) * Screen.devicePixelRatio * (zoom > 1 ? 3 : 1), Math.max(1, stage.height) * Screen.devicePixelRatio * (zoom > 1 ? 3 : 1))
            fillMode: Image.PreserveAspectFit
            asynchronous: true
            retainWhileLoading: true
            Behavior on scale { NumberAnimation { duration: 120 } }
            DragHandler { enabled: picture.zoom > 1 }
            TapHandler { onDoubleTapped: { picture.zoom > 1 ? viewer.reset() : picture.zoomTo(2.5) } }
            WheelHandler { acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad; onWheel: event => picture.zoomTo(picture.zoom * (event.angleDelta.y > 0 ? 1.15 : 1 / 1.15)) }
        }
        Loader {
            anchors.fill: parent
            active: viewer.visible && viewer.isVideo && viewer.path !== ""
            sourceComponent: VideoPlayer { path: viewer.path }
        }
        Icon {
            anchors.centerIn: parent
            visible: viewer.visible && !viewer.path
            iconName: "refresh"
            size: 40
            color: Theme.accent
            RotationAnimation on rotation { running: viewer.visible && !viewer.path; from: 0; to: 360; duration: 900; loops: Animation.Infinite }
        }
    }

    Item {
        id: bar
        width: parent.width
        height: 66
        Avatar { x: 20; anchors.verticalCenter: parent.verticalCenter; size: 40; visible: !!viewer.item; person: viewer.item ? viewer.item.sender : "" }
        Column {
            x: viewer.item ? 74 : 24
            width: parent.width - x - tools.width - 30
            anchors.verticalCenter: parent.verticalCenter
            Label { width: parent.width; text: viewer.item ? viewer.item.name : viewer.title; size: 16; strong: true }
            Label { width: parent.width; visible: !!viewer.item; text: viewer.item ? viewer.item.time : ""; size: 13; dim: true }
        }
        Row {
            id: tools
            anchors { right: parent.right; rightMargin: 16; verticalCenter: parent.verticalCenter }
            spacing: 6
            IconButton { visible: !viewer.isVideo; iconName: picture.zoom > 1 ? "zoom-out" : "zoom-in"; hint: qsTr("Zoom"); onClicked: picture.zoom > 1 ? viewer.reset() : picture.zoomTo(2.5) }
            IconButton { visible: !!viewer.item; iconName: "chats"; hint: qsTr("Go to message"); onClicked: { const message = viewer.item.message; viewer.close(); Core.send({ do: "go_to", message: message }) } }
            IconButton { visible: !!viewer.item; iconName: "star"; hint: qsTr("Star"); onClicked: Core.send({ do: "star", messages: [viewer.item.message], on: true }) }
            IconButton { visible: !!viewer.item; iconName: "forwarded"; hint: qsTr("Forward"); onClicked: { const message = viewer.item.message; viewer.close(); Ui.dialog("forward", { messages: [message] }) } }
            IconButton { visible: !viewer.isVideo && viewer.path !== ""; iconName: "copy"; hint: qsTr("Copy"); onClicked: { Desktop.copyPicture(viewer.path); Ui.toast(qsTr("Image copied")) } }
            IconButton { visible: !!viewer.item; iconName: "download"; hint: qsTr("Save as…"); onClicked: Core.send({ do: "save_as", message: viewer.item.message }) }
            IconButton { iconName: "close"; hint: qsTr("Close"); onClicked: viewer.close() }
        }
    }
    IconButton { anchors { left: parent.left; leftMargin: 18; verticalCenter: stage.verticalCenter } visible: viewer.current > 0; fill: Theme.surfaceHighlight; iconName: "chevron-left"; hint: qsTr("Previous"); onClicked: viewer.step(-1) }
    IconButton { anchors { right: parent.right; rightMargin: 18; verticalCenter: stage.verticalCenter } visible: viewer.current < viewer.items.length - 1; fill: Theme.surfaceHighlight; iconName: "chevron-right"; hint: qsTr("Next"); onClicked: viewer.step(1) }

    ListView {
        id: strip
        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 10 }
        width: Math.min(parent.width - 40, contentWidth)
        height: viewer.items.length > 1 ? 72 : 0
        orientation: ListView.Horizontal
        spacing: 5
        clip: true
        model: viewer.items
        currentIndex: viewer.current
        preferredHighlightBegin: width / 2 - 36
        preferredHighlightEnd: width / 2 + 36
        highlightRangeMode: ListView.ApplyRange
        highlightMoveDuration: 160
        delegate: Item {
            id: small
            required property var modelData
            required property int index
            width: 72
            height: 72
            opacity: viewer.current === index ? 1 : 0.55
            RoundedImage { anchors { fill: parent; margins: viewer.current === small.index ? 0 : 3 } path: small.modelData.video ? "" : small.modelData.path || ""; preview: small.modelData.thumbnail || ""; radius: 6 }
            Icon { anchors.centerIn: parent; visible: small.modelData.video; iconName: "play"; size: 26; color: "white" }
            HoverHandler { cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: viewer.step(small.index - viewer.current) }
        }
    }
}
